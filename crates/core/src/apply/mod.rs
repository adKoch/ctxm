//! Planning an apply: everything a template does to a project, worked out before anything is
//! written, so it can be shown for review first (ADR-008, ADR-014 §3). Pure: the library and the
//! project are read through their ports, and the caller writes `ApplyPlan::write_plan` with
//! `ProjectFiles::write_all` once the user agrees.

pub(crate) mod code;
mod error;
pub(crate) mod format;
pub(crate) mod fragments;
pub(crate) mod identity;
mod plan;
pub(crate) mod targets;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use code::{risks_of, CodeRisk};
pub use error::ApplyError;
pub(crate) use plan::{applied_file, managed_file, planned_file};
pub use plan::{ApplyPlan, ChangeKind, PlannedFile};

use crate::history::{load_history, missing_folders, AppliedTemplate, HistoryError, ProjectFiles};
use crate::library::{flatten, problem_with, LibraryStore};
use crate::rendering::{ProjectBuiltins, RenderContext};

/// What to apply and with which values. `source` and `commit` pin the library the store reads
/// (the adapter chose the commit when it was opened); they go into the history as they are.
#[derive(Debug, Clone, Copy)]
pub struct ApplyRequest<'a> {
    pub template: &'a str,
    pub source: &'a str,
    pub commit: &'a str,
    /// The project's values; they win over the template's defaults (ADR-007).
    pub values: &'a BTreeMap<String, String>,
    pub project: &'a ProjectBuiltins,
}

/// The plan of applying `request.template` to the project, or the one reason it cannot be
/// applied. Nothing is written: the project is only read.
pub fn plan_apply(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<ApplyPlan, ApplyError> {
    let values = project_values(project, request)?;
    let flattened = flatten(library, request.template)?;
    let fragments = fragments::read(library, &flattened.entries)?;
    let context = RenderContext::new(&flattened.variables, &values, request.project);
    let rendered = fragments::render(fragments, &context)?;
    let targets = targets::combine(&|path| Ok(project.read(path)?), &rendered)?;
    let folders = missing_folders(project, created_paths(&targets))?;
    let after = ProjectAfter {
        values,
        targets,
        folders,
    };
    plan::compose(request, &rendered, after)
}

/// What the apply leaves in the project.
struct ProjectAfter {
    values: BTreeMap<String, String>,
    targets: Vec<targets::Target>,
    /// The folders the write creates for the targets (DEF-002).
    folders: Vec<String>,
}

/// The managed files the write creates: their folders are recorded if the write makes them.
fn created_paths(targets: &[targets::Target]) -> impl Iterator<Item = &str> {
    let created = targets.iter().filter(|target| target.before.is_none());
    let managed = created.filter(|target| target.merge_type.is_some());
    managed.map(|target| target.path.as_str())
}

/// The values the history will hold: those a lock without templates kept, then the request's.
/// A project with an applied template is refused: in 0.1 a project has one template, and the
/// same one again is an update.
fn project_values(
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<BTreeMap<String, String>, ApplyError> {
    let mut values = match load_history(project)? {
        Some(history) => {
            refuse_applied(&history.templates, request.template)?;
            history.values
        }
        None => BTreeMap::new(),
    };
    values.extend(request.values.clone());
    check_value_names(&values)?;
    Ok(values)
}

fn refuse_applied(applied: &[AppliedTemplate], requested: &str) -> Result<(), ApplyError> {
    let Some(first) = applied.first() else {
        return Ok(());
    };
    if applied.iter().any(|template| template.name == requested) {
        return Err(ApplyError::AlreadyApplied(requested.to_string()));
    }
    Err(ApplyError::OtherTemplateApplied {
        applied: first.name.clone(),
        requested: requested.to_string(),
    })
}

pub(crate) fn check_value_names(values: &BTreeMap<String, String>) -> Result<(), ApplyError> {
    for name in values.keys() {
        if let Some(problem) = problem_with(name) {
            let name = name.clone();
            return Err(HistoryError::InvalidValue { name, problem }.into());
        }
    }
    Ok(())
}
