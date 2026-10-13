//! Planning an update: bringing a template's changes at a newer library commit into a project
//! that applied it, keeping local edits and marking conflicts (ADR-004, ADR-007, ADR-008,
//! ADR-014). Every managed file is re-rendered and merged three ways: the stored `rendered` copy
//! is the base, the file on disk is ours, the new render is theirs. Pure: the library and the
//! project are only read, and the caller writes `UpdatePlan::write_plan` once the user agrees.

mod error;
mod files;
mod identity;
mod kept;
pub(crate) mod merge;
mod new_target;
mod plan;
mod released;
mod up_to_date;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use error::UpdateError;
pub use plan::{UpdateChange, UpdatePlan, UpdatedFile};

use crate::apply::{check_value_names, fragments, targets, ApplyRequest};
use crate::history::{
    load_history, missing_folders, read_base, History, ProjectFile, ProjectFiles,
};
use crate::library::{flatten, LibraryStore};
use crate::rendering::{ProjectBuiltins, RenderContext};

use files::{decide, Before, FileUpdate};
use plan::{compose, history_after, Parts};

/// The template to update and the pin it goes to. `source` and `commit` pin the library the
/// store reads; they go into the history as they are.
#[derive(Debug, Clone, Copy)]
pub struct UpdateRequest<'a> {
    pub template: &'a str,
    pub source: &'a str,
    pub commit: &'a str,
    /// Values that win over the project's values in the history (ADR-007), and are kept there.
    pub values: &'a BTreeMap<String, String>,
    pub project: &'a ProjectBuiltins,
}

impl<'a> UpdateRequest<'a> {
    fn as_apply(&self) -> ApplyRequest<'a> {
        ApplyRequest {
            template: self.template,
            source: self.source,
            commit: self.commit,
            values: self.values,
            project: self.project,
        }
    }
}

/// The plan of updating `request.template` in the project, or the one reason it cannot be
/// planned. Nothing is written: the project is only read.
pub fn plan_update(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    request: &UpdateRequest,
) -> Result<UpdatePlan, UpdateError> {
    let before = applied_history(project, request.template)?;
    let mut history = history_after(&before, request);
    check_value_names(&history.values)?;
    let rendered = render(library, request, &history.values)?;
    let reading = Before {
        project,
        history: &before,
        template: request.template,
    };
    let theirs = targets::combine(&|path| combined_onto(&reading, path), &rendered)?;
    let updates = decide(&reading, theirs)?;
    history.folders.extend(created_folders(project, &updates)?);
    let parts = Parts {
        request,
        before: before.clone(),
        history,
        fragments: &rendered,
    };
    compose(parts, updates)
}

/// The template's fragments at the new commit, rendered with the history's values (ADR-007).
fn render(
    library: &dyn LibraryStore,
    request: &UpdateRequest,
    values: &BTreeMap<String, String>,
) -> Result<Vec<fragments::RenderedFragment>, UpdateError> {
    let flattened = flatten(library, request.template)?;
    let fragments = fragments::read(library, &flattened.entries)?;
    let context = RenderContext::new(&flattened.variables, values, request.project);
    Ok(fragments::render(fragments, &context)?)
}

/// The folders the update makes for the files it creates, recorded with the apply's, so that an
/// unapply removes them too (DEF-002).
fn created_folders(
    project: &dyn ProjectFiles,
    updates: &[FileUpdate],
) -> Result<Vec<String>, UpdateError> {
    let created = updates.iter().map(|update| &update.review.file);
    let created = created.filter(|file| file.change == UpdateChange::Create);
    Ok(missing_folders(
        project,
        created.map(|file| file.path.as_str()),
    )?)
}

fn applied_history(project: &dyn ProjectFiles, template: &str) -> Result<History, UpdateError> {
    let history = load_history(project)?;
    let applied = history.filter(|history| history.templates.iter().any(|t| t.name == template));
    applied.ok_or_else(|| UpdateError::NotApplied(template.to_string()))
}

/// The new fragments go onto what an apply combined them onto: a managed file's stored base
/// (none when the apply created it), so a template that did not change renders the stored
/// `rendered` copy again; a new target's file on disk.
fn combined_onto(
    reading: &Before,
    path: &str,
) -> Result<Option<ProjectFile>, crate::apply::ApplyError> {
    let Some(managed) = reading.managed(path) else {
        return Ok(reading.project.read(path)?);
    };
    let base = read_base(reading.project, managed)?;
    Ok(base.map(|bytes| ProjectFile {
        bytes,
        executable: false,
    }))
}
