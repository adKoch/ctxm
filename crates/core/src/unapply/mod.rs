//! Planning an unapply: giving a project back the files a template changed (ADR-004, ADR-008,
//! ADR-014, REQ-001 §6 "unapply restores the original files"). Each managed file goes back to its
//! stored base, merged three ways so local edits stay where they merge cleanly: the stored
//! `rendered` copy is the base, the file on disk is ours, the stored base is theirs. A file that
//! cannot be given back cleanly is left as it is and reported, and its original stays in
//! `.ctxm/`. Pure: the project is only read, and the caller writes `UnapplyPlan::write_plan` once
//! the user agrees. Taking one template out of several re-plans the others (`template.rs`);
//! taking every template out gives every file back as above (`UnapplyRequest::Everything`).

mod after;
mod compose;
mod error;
mod file;
mod given_back;
mod identity;
mod inputs;
mod original;
mod own;
mod plan;
mod remaining;
mod restore;
mod template;

#[cfg(test)]
mod tests;

pub use error::UnapplyError;
pub(crate) use given_back::release;
pub(crate) use identity::taken_out_id;
pub use plan::{KeptReason, OriginalFlag, UnappliedFile, UnapplyChange, UnapplyPlan};
pub(crate) use remaining::finish_taken_out;
pub use template::{pin_after, pin_after_instance, plan_unapplying, TakeOut, Unapplying};

use crate::history::{load_history, History, ManagedFile, ProjectFiles, TemplateInstance};
use crate::library::OWN_LAYER;
use crate::rendering::ProjectBuiltins;
use compose::Unapplied;
use file::{FileUnapply, Record};
use own::OwnParts;

/// What to unapply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnapplyRequest<'a> {
    /// Every file of the plain template instance, then the instance itself (bare-name resolution
    /// refuses with `Ambiguous` when only preset instances of that template are applied).
    Template(&'a str),
    /// Every file of the exact `(template, presets)` instance, then the instance itself.
    Instance(&'a TemplateInstance),
    /// Every managed file, then every template (REQ-009 §2.2): each file goes back to its
    /// original as for `Template`, whichever templates wrote it. On a project with one template
    /// the plan is `Template`'s but for its identifier.
    Everything,
    /// One managed file; its template and the other files stay managed.
    File(&'a str),
    /// One managed file, given back as its original was before the first apply, content and
    /// executable flag, discarding the user's edits to it; the rest stays managed. A file the
    /// apply created has no original: `UnapplyError::NoOriginal`.
    TakeOriginal(&'a str),
}

impl UnapplyRequest<'_> {
    /// The managed files the request covers, in the history's order: every one when no template
    /// is left, the own layer's included.
    fn select<'h>(&self, history: &'h History) -> Result<Vec<&'h ManagedFile>, UnapplyError> {
        if let Some(target) = self.target_instance() {
            let found = match history.resolve_instance(&target) {
                Ok(Some(applied)) => applied,
                Ok(None) => return Err(UnapplyError::NotApplied(target.label())),
                Err(ambiguous) => return Err(UnapplyError::Ambiguous(ambiguous)),
            };
            if self.leaves_no_template(history) {
                return Ok(history.files.iter().collect());
            }
            let label = found.label();
            return Ok(history
                .files
                .iter()
                .filter(|f| f.belongs_to(&label))
                .collect());
        }
        if self.leaves_no_template(history) {
            return Ok(history.files.iter().collect());
        }
        match *self {
            Self::File(path) | Self::TakeOriginal(path) if history.file(path).is_some() => {
                Ok(history.files.iter().filter(|f| f.path == path).collect())
            }
            _ => Err(self.not_found()),
        }
    }

    pub(super) fn target_instance(&self) -> Option<TemplateInstance> {
        match *self {
            Self::Template(name) => Some(TemplateInstance::plain(name)),
            Self::Instance(instance) => Some(instance.clone()),
            Self::Everything | Self::File(_) | Self::TakeOriginal(_) => None,
        }
    }

    /// Whether the project has templates and the request takes every one out: ctxm then leaves
    /// the project, the own layer too (REQ-009 §2a.8). One file does when no other file of a
    /// template is left (a file held by an earlier unapply, then settled).
    fn leaves_no_template(&self, history: &History) -> bool {
        match (*self, history.templates.as_slice()) {
            (Self::Everything, templates) => !templates.is_empty(),
            (Self::Template(name), [only]) => only.matches_instance(&TemplateInstance::plain(name)),
            (Self::Instance(instance), [only]) => only.matches_instance(instance),
            (Self::File(path) | Self::TakeOriginal(path), _) => {
                history.file(path).is_some() && only_own_layer_besides(history, path)
            }
            _ => false,
        }
    }

    fn not_found(&self) -> UnapplyError {
        match *self {
            Self::Template(name) => UnapplyError::NotApplied(name.to_string()),
            Self::Instance(instance) => UnapplyError::NotApplied(instance.label()),
            Self::Everything => UnapplyError::NothingApplied,
            Self::File(path) | Self::TakeOriginal(path) => {
                UnapplyError::NotManaged(path.to_string())
            }
        }
    }

    /// The own layer's parts that stay as plain text: none while a template is left.
    fn own_parts(
        &self,
        project: &dyn ProjectFiles,
        history: &History,
        builtins: &ProjectBuiltins,
    ) -> Result<OwnParts, UnapplyError> {
        if self.leaves_no_template(history) {
            OwnParts::read(project, history, builtins)
        } else {
            Ok(OwnParts::none())
        }
    }

    /// What the request does to one selected file. Taking an original back gives exactly the
    /// original (ADR-016), own part included; the own layer's other files are given back as by
    /// any unapply.
    fn unapply(
        &self,
        project: &dyn ProjectFiles,
        managed: &ManagedFile,
        own: &OwnParts,
    ) -> Result<FileUnapply, UnapplyError> {
        match *self {
            Self::TakeOriginal(path) if managed.path == path => original::take(project, managed),
            _ => file::unapply_keeping(project, managed, own),
        }
    }
}

/// Whether every managed file but `path` is written by the own layer alone.
fn only_own_layer_besides(history: &History, path: &str) -> bool {
    let others = history.files.iter().filter(|file| file.path != path);
    others
        .flat_map(|file| &file.templates)
        .all(|name| name == OWN_LAYER)
}

/// The plan of unapplying what `request` names, or the one reason it cannot be planned. When no
/// template is left, the own parts are rendered with `builtins` and stay as plain text. Nothing
/// is written: the project is only read.
pub fn plan_unapply(
    project: &dyn ProjectFiles,
    request: UnapplyRequest,
    builtins: &ProjectBuiltins,
) -> Result<UnapplyPlan, UnapplyError> {
    let before = load_history(project)?.ok_or_else(|| request.not_found())?;
    let selected = request.select(&before)?;
    refuse_conflicted(&selected)?;
    let own = request.own_parts(project, &before, builtins)?;
    let mut files = Vec::new();
    for managed in selected {
        files.push(request.unapply(project, managed, &own)?);
    }
    let own_leaving = own.leaving(project, &held_paths(&files))?;
    let unapplied = Unapplied {
        request,
        files,
        own_leaving,
    };
    compose::compose(&before, unapplied)
}

/// The files left with their original, which keep their own part for a later unapply.
fn held_paths(files: &[FileUnapply]) -> Vec<&str> {
    let held = files
        .iter()
        .filter(|file| matches!(file.record, Record::Held));
    held.map(|file| file.review.file.path.as_str()).collect()
}

/// A file an update left conflicted holds markers the user has not settled: unapplying it would
/// take them for edits (ADR-004: conflicts are never resolved silently).
fn refuse_conflicted(selected: &[&ManagedFile]) -> Result<(), UnapplyError> {
    match selected.iter().find(|managed| managed.conflicted) {
        Some(managed) => Err(UnapplyError::Conflicted(managed.path.clone())),
        None => Ok(()),
    }
}
