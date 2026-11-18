//! Planning an unapply: giving a project back the files a template changed (ADR-004, ADR-008,
//! ADR-014, REQ-001 §6 "unapply restores the original files"). Each managed file goes back to its
//! stored base, merged three ways so local edits stay where they merge cleanly: the stored
//! `rendered` copy is the base, the file on disk is ours, the stored base is theirs. A file that
//! cannot be given back cleanly is left as it is and reported, and its original stays in
//! `.ctxm/`. Pure: the project is only read, and the caller writes `UnapplyPlan::write_plan` once
//! the user agrees. Taking one template out of several re-plans the others (`template.rs`);
//! taking every template out gives every file back as above (`UnapplyRequest::Everything`).

mod error;
mod file;
mod given_back;
mod identity;
mod inputs;
mod original;
mod plan;
mod remaining;
mod restore;
mod template;

#[cfg(test)]
mod tests;

pub use error::UnapplyError;
pub(crate) use given_back::give_back;
pub(crate) use identity::taken_out_id;
pub use plan::{KeptReason, OriginalFlag, UnappliedFile, UnapplyChange, UnapplyPlan};
pub(crate) use remaining::finish_taken_out;
pub use template::{pin_after, plan_unapplying, TakeOut, Unapplying};

use crate::history::{load_history, History, ManagedFile, ProjectFiles};
use file::FileUnapply;

/// What to unapply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnapplyRequest<'a> {
    /// Every file of the template, then the template itself.
    Template(&'a str),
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
    /// The managed files the request covers, in the history's order.
    fn select<'h>(&self, history: &'h History) -> Result<Vec<&'h ManagedFile>, UnapplyError> {
        match *self {
            Self::Template(name) if history.templates.iter().any(|t| t.name == name) => Ok(history
                .files
                .iter()
                .filter(|f| f.belongs_to(name))
                .collect()),
            Self::Everything if !history.templates.is_empty() => Ok(history.files.iter().collect()),
            Self::File(path) | Self::TakeOriginal(path) if history.file(path).is_some() => {
                Ok(history.files.iter().filter(|f| f.path == path).collect())
            }
            _ => Err(self.not_found()),
        }
    }

    fn not_found(&self) -> UnapplyError {
        match *self {
            Self::Template(name) => UnapplyError::NotApplied(name.to_string()),
            Self::Everything => UnapplyError::NothingApplied,
            Self::File(path) | Self::TakeOriginal(path) => {
                UnapplyError::NotManaged(path.to_string())
            }
        }
    }

    /// What the request does to one selected file.
    fn unapply(
        &self,
        project: &dyn ProjectFiles,
        managed: &ManagedFile,
    ) -> Result<FileUnapply, UnapplyError> {
        match self {
            Self::TakeOriginal(_) => original::take(project, managed),
            Self::Template(_) | Self::Everything | Self::File(_) => file::unapply(project, managed),
        }
    }
}

/// The plan of unapplying what `request` names, or the one reason it cannot be planned. Nothing
/// is written: the project is only read.
pub fn plan_unapply(
    project: &dyn ProjectFiles,
    request: UnapplyRequest,
) -> Result<UnapplyPlan, UnapplyError> {
    let before = load_history(project)?.ok_or_else(|| request.not_found())?;
    let selected = request.select(&before)?;
    refuse_conflicted(&selected)?;
    let mut files = Vec::new();
    for managed in selected {
        files.push(request.unapply(project, managed)?);
    }
    plan::compose(&before, request, files)
}

/// A file an update left conflicted holds markers the user has not settled: unapplying it would
/// take them for edits (ADR-004: conflicts are never resolved silently).
fn refuse_conflicted(selected: &[&ManagedFile]) -> Result<(), UnapplyError> {
    match selected.iter().find(|managed| managed.conflicted) {
        Some(managed) => Err(UnapplyError::Conflicted(managed.path.clone())),
        None => Ok(()),
    }
}
