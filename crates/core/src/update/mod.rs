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
mod pinned;
mod plan;
mod released;
mod scope;
mod targets;
mod up_to_date;
mod whole;
mod writers;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

pub use error::UpdateError;
pub use plan::{UpdateChange, UpdatePlan, UpdatedFile};
pub use scope::{plan_scoped_update, plan_update, ScopedUpdate, UpdateScope, UpdateTo};
pub use targets::Downgrade;

use crate::apply::{ApplyError, ApplyRequest};
use crate::draft::OwnFragment;
use crate::history::{load_history, read_own_layer, AppliedTemplate, History, ProjectFiles};
use crate::library::Library;
use crate::rendering::ProjectBuiltins;

pub(crate) use files::GiveBack;
pub(crate) use pinned::listed_at;
use targets::Chosen;
use whole::{plan_marked, plan_whole, Recording, Whole};
pub(crate) use whole::{Drafting, MarkedPlan};

/// The library an update is planned in: `source` and `commit` pin the state the store reads, the
/// commit a template never released, or one added, is pinned to (`plan_update` moves the others
/// to their latest version).
#[derive(Debug, Clone, Copy)]
pub struct UpdateRequest<'a> {
    /// A template the project must have applied; `plan_update` moves every template of the project.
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

/// The plan of adding `request.template` at the end of the project's templates, `before` (one
/// or more): the new whole is planned as an update to the request's commit (ADR-022 §1–2), so
/// the owner's edits and the other templates' parts are kept. The caller checked that the
/// template is not listed yet.
pub(crate) fn plan_added(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added: Added,
) -> Result<UpdatePlan, ApplyError> {
    plan_added_as(library, project, added, Recording::Added)
}

/// `plan_added` with the new template at `pin`, the pin its request chose, and the others at the
/// pins they have; every version pin the project records must still be what its release names.
pub(crate) fn plan_added_pinned(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added: Added,
    pin: AppliedTemplate,
) -> Result<UpdatePlan, ApplyError> {
    let mut pins = added.before.templates.clone();
    pins.push(pin);
    let chosen = Chosen {
        pins,
        downgrades: Vec::new(),
    };
    plan_added_as(library, project, added, Recording::Update(chosen))
}

fn plan_added_as(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added: Added,
    recording: Recording,
) -> Result<UpdatePlan, ApplyError> {
    let mut templates = template_names(&added.before);
    templates.push(added.request.template.to_string());
    let own = read_own_layer(project, &added.before)?;
    let whole = Whole {
        before: added.before,
        templates,
        own: &own,
        request: &added.request,
        recording,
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
) -> Result<UpdatePlan, ApplyError> {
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
) -> Result<MarkedPlan, ApplyError> {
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

fn applied_history(project: &dyn ProjectFiles, template: &str) -> Result<History, UpdateError> {
    let history = load_history(project)?;
    let applied = history.filter(|history| history.templates.iter().any(|t| t.name == template));
    applied.ok_or_else(|| UpdateError::NotApplied(template.to_string()))
}
