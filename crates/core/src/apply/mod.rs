//! Planning an apply: everything a template does to a project, worked out before anything is
//! written, so it can be shown for review first (ADR-008, ADR-014 §3). Pure: the library and the
//! project are read through their ports, and the caller writes `ApplyPlan::write_plan` with
//! `ProjectFiles::write_all` once the user agrees.

pub(crate) mod attribution;
pub(crate) mod code;
mod error;
pub(crate) mod format;
pub(crate) mod fragments;
pub(crate) mod identity;
mod pin;
mod pinned;
mod plan;
pub(crate) mod targets;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use attribution::{FileMarks, LineMark};
pub use code::{risks_of, CodeRisk};
pub use error::ApplyError;
pub use pin::choose_pin;
pub(crate) use pin::{commit_pin, pinned_to, version_pin};
use pinned::ApplyingAt;
pub use pinned::{plan_applying_to, PinnedApply};
pub(crate) use plan::{applied_file, managed_file, planned_file};
pub use plan::{ApplyPlan, ChangeKind, PlannedFile};

use crate::history::{
    load_history, missing_folders, AppliedTemplate, HistoryError, ProjectFiles, TemplatePin,
};
use crate::library::{clashes_of_plan, flatten_listed, problem_with, Library, PlanClashes};
use crate::rendering::{ProjectBuiltins, RenderContext};
use crate::update::{listed_at, plan_added, Added, UpdatePlan, UpdateRequest};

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

/// The plan of applying a template: the project's first, or one added after the project's
/// templates (REQ-009 §2.1, ADR-022 §2).
#[derive(Debug)]
pub enum Applying {
    First(ApplyPlan),
    /// The new whole planned as an update: the templates there were stay at their pins and the
    /// added one is read at its own (`plan_applying_to`), merged three ways with the files on
    /// disk, so it can leave conflicts and drop files as an update does.
    Added(UpdatePlan),
}

/// The plan of applying `request.template` to the project, or the one reason it cannot be
/// applied: a template the project lists already is refused. Nothing is written: the project is
/// only read.
#[cfg_attr(not(test), allow(dead_code))] // the pin-less path only the core tests still plan through
pub(crate) fn plan_applying(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<Applying, ApplyError> {
    let Some(before) = load_history(project)?.filter(|history| !history.templates.is_empty())
    else {
        return Ok(Applying::First(plan_apply(library, project, request)?));
    };
    refuse_applied(&before.templates, request.template)?;
    let added = Added {
        before,
        request: as_update(request),
    };
    let plan = plan_added(library, project, added)?;
    Ok(Applying::Added(plan))
}

/// The added template's request: every template of the whole goes to its pin.
fn as_update<'a>(request: &ApplyRequest<'a>) -> UpdateRequest<'a> {
    UpdateRequest {
        template: request.template,
        source: request.source,
        commit: request.commit,
        values: request.values,
        project: request.project,
    }
}

/// The plan of the project's first template (`plan_applying` plans both cases). A project that
/// has templates is refused: the same one again is an update, another one is added with
/// `plan_applying`. Nothing is written: the project is only read.
#[cfg_attr(not(test), allow(dead_code))] // as `plan_applying`
pub(crate) fn plan_apply(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<ApplyPlan, ApplyError> {
    let pin = TemplatePin::Commit(request.commit.to_string());
    plan_apply_at(library, project, ApplyingAt::new(*request, pin))
}

/// `plan_apply` for `at.template`, read at the pin it records (`choose_pin`), with the clashes
/// found from the very templates it flattened.
// One step per stage of the apply reads better than parts taking four arguments each: 23 lines.
fn plan_apply_at(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    at: ApplyingAt,
) -> Result<ApplyPlan, ApplyError> {
    let ApplyingAt { request, template } = at;
    let values = project_values(project, &request)?;
    let listed = listed_at(library, std::slice::from_ref(&template), request.commit)?;
    let flattened = flatten_listed(library, &listed)?;
    let fragments = fragments::read(library, &flattened.entries)?;
    let context = RenderContext::new(&flattened.variables, &values, request.project);
    let rendered = fragments::render(fragments, &context)?;
    let targets = targets::combine(&|path| Ok(project.read(path)?), &rendered)?;
    let folders = missing_folders(project, created_paths(&targets))?;
    let after = ProjectAfter {
        values,
        targets,
        folders,
        template,
        clashes: clashes_of_plan(library, &listed, request.commit),
    };
    plan::compose(&request, &rendered, after)
}

/// What the apply leaves in the project, and the clash warning of the templates it reads.
struct ProjectAfter {
    values: BTreeMap<String, String>,
    targets: Vec<targets::Target>,
    /// The folders the write creates for the targets (DEF-002).
    folders: Vec<String>,
    /// The template as the lock records it.
    template: AppliedTemplate,
    clashes: PlanClashes,
}

/// The managed files the write creates: their folders are recorded if the write makes them.
fn created_paths(targets: &[targets::Target]) -> impl Iterator<Item = &str> {
    let created = targets.iter().filter(|target| target.before.is_none());
    let managed = created.filter(|target| target.merge_type.is_some());
    managed.map(|target| target.path.as_str())
}

/// The values the history will hold: those a lock without templates kept, then the request's.
/// A project with an applied template is refused: this is its first template.
fn project_values(
    project: &dyn ProjectFiles,
    request: &ApplyRequest,
) -> Result<BTreeMap<String, String>, ApplyError> {
    let mut values = match load_history(project)? {
        Some(history) => {
            refuse_applied(&history.templates, request.template)?;
            refuse_added(&history.templates, request.template)?;
            history.values
        }
        None => BTreeMap::new(),
    };
    values.extend(request.values.clone());
    check_value_names(&values)?;
    Ok(values)
}

/// The same template again is an update's job.
fn refuse_applied(applied: &[AppliedTemplate], requested: &str) -> Result<(), ApplyError> {
    if applied.iter().any(|template| template.name == requested) {
        return Err(ApplyError::AlreadyApplied(requested.to_string()));
    }
    Ok(())
}

fn refuse_added(applied: &[AppliedTemplate], requested: &str) -> Result<(), ApplyError> {
    let Some(first) = applied.first() else {
        return Ok(());
    };
    Err(ApplyError::NotFirst {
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
