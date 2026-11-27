//! Planning an update: bringing the changes of every template of a project at a newer library
//! commit into the project, keeping local edits and marking conflicts (ADR-004, ADR-007, ADR-008,
//! ADR-014). The project's templates are flattened as one whole in the order the history keeps
//! them (ADR-022 §1–2), and every managed file is re-rendered and merged three ways: the stored
//! `rendered` copy is the base, the file on disk is ours, the new render is theirs. Pure: the
//! library and the project are only read, and the caller writes `UpdatePlan::write_plan` once
//! the user agrees. A draft's whole, with the project's own layer on top, is planned with the
//! same steps (`plan_drafted`, ADR-022 §4).

mod error;
pub(crate) mod files;
mod identity;
mod kept;
pub(crate) mod merge;
mod new_target;
mod plan;
mod released;
mod up_to_date;
mod whole;
mod writers;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use error::UpdateError;
pub use plan::{UpdateChange, UpdatePlan, UpdatedFile};

use crate::apply::{ApplyError, ApplyRequest};
use crate::draft::OwnFragment;
use crate::history::{load_history, read_own_layer, History, ProjectFiles};
use crate::library::Library;
use crate::rendering::ProjectBuiltins;

pub(crate) use files::GiveBack;
use whole::{plan_marked, plan_whole, Recording, Whole};
pub(crate) use whole::{Drafting, MarkedPlan};

/// The pin every template of the project goes to. `source` and `commit` pin the library the
/// store reads; they go into the history as they are.
#[derive(Debug, Clone, Copy)]
pub struct UpdateRequest<'a> {
    /// A template the project must have applied; every template of the project is updated.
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

/// The plan of updating every template of the project that applied `request.template`, or the
/// one reason it cannot be planned. Nothing is written: the project is only read.
pub fn plan_update(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &UpdateRequest,
) -> Result<UpdatePlan, UpdateError> {
    let before = applied_history(project, request.template)?;
    let templates = template_names(&before);
    let own = read_own_layer(project, &before)?;
    let whole = Whole {
        before,
        templates,
        own: &own,
        request,
        recording: Recording::Update,
    };
    plan_whole(library, project, whole)
}

/// The plan of adding `request.template` at the end of the project's templates, `before` (one
/// or more): the new whole is planned as an update to the request's commit (ADR-022 §1–2), so
/// the owner's edits and the other templates' parts are kept. The caller checked that the
/// template is not listed yet.
pub(crate) fn plan_added(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added: Added,
) -> Result<UpdatePlan, UpdateError> {
    let mut templates = template_names(&added.before);
    templates.push(added.request.template.to_string());
    let own = read_own_layer(project, &added.before)?;
    let whole = Whole {
        before: added.before,
        templates,
        own: &own,
        request: &added.request,
        recording: Recording::Update,
    };
    plan_whole(library, project, whole)
}

/// A template added to a project: the history before, and the apply's request as an update's.
pub(crate) struct Added<'a> {
    pub before: History,
    pub request: UpdateRequest<'a>,
}

/// The plan of taking `out.request.template` out of the project's templates, `out.before` (two
/// or more): the others are planned as one whole and keep the pins they had (ADR-022 §2), the
/// library read at the request's, and the files none of them writes are given back by
/// `out.give_back`. The caller checked that the template is listed.
pub(crate) fn plan_taken_out(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    out: TakenOut,
) -> Result<UpdatePlan, UpdateError> {
    let mut templates = template_names(&out.before);
    templates.retain(|name| name != out.request.template);
    let own = read_own_layer(project, &out.before)?;
    let whole = Whole {
        before: out.before,
        templates,
        own: &own,
        request: &out.request,
        recording: Recording::TakenOut(out.give_back),
    };
    plan_whole(library, project, whole)
}

/// A template taken out of a project: the history before, the request naming it with the pin
/// of the templates left, and how a file only it wrote is given back.
pub(crate) struct TakenOut<'a> {
    pub before: History,
    pub request: UpdateRequest<'a>,
    pub give_back: GiveBack,
}

/// A draft's whole (ADR-022 §4): its templates in order with its own layer on top, planned onto
/// the project's history `before` (empty for a new folder) at the request's pin.
pub(crate) struct Drafted<'a> {
    pub before: History,
    pub templates: Vec<String>,
    pub own: &'a [OwnFragment],
    /// Its `template` names none of the draft's: only a plan's identifier reads it.
    pub request: UpdateRequest<'a>,
    pub drafting: Drafting,
}

/// The plan of making a draft the project's setup, planned with the steps of every other plan,
/// and the marks of each file's lines (REQ-009 §2.4, §2.6, §3). Nothing is written.
pub(crate) fn plan_drafted(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    drafted: Drafted,
) -> Result<MarkedPlan, UpdateError> {
    let whole = Whole {
        before: drafted.before,
        templates: drafted.templates,
        own: drafted.own,
        request: &drafted.request,
        recording: Recording::Drafted(drafted.drafting),
    };
    plan_marked(library, project, whole)
}

/// The project's templates in the order the history keeps them. The whole is flattened from
/// these names; its joined name is never recorded.
pub(crate) fn template_names(history: &History) -> Vec<String> {
    let names = history
        .templates
        .iter()
        .map(|template| template.name.clone());
    names.collect()
}

/// The failure of a plan that looks up no applied template (adding one, taking one out of
/// several, previewing or applying a draft): only the planning itself can fail, as in an apply.
pub(crate) fn planning_failure(error: UpdateError) -> ApplyError {
    match error {
        UpdateError::Plan(error) => error,
        UpdateError::NotApplied(template) => {
            unreachable!("no applied template `{template}` is looked up")
        }
    }
}

fn applied_history(project: &dyn ProjectFiles, template: &str) -> Result<History, UpdateError> {
    let history = load_history(project)?;
    let applied = history.filter(|history| history.templates.iter().any(|t| t.name == template));
    applied.ok_or_else(|| UpdateError::NotApplied(template.to_string()))
}
