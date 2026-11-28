//! Adding a template at the end of a project's templates (ADR-022 §1–2): the new whole is
//! planned as an update, so the owner's edits and the other templates' parts are kept.

use crate::apply::ApplyError;
use crate::history::{read_own_layer, AppliedTemplate, History, ProjectFiles};
use crate::library::Library;

use super::targets::Chosen;
use super::whole::{plan_whole, Recording, Whole};
use super::{template_names, UpdatePlan, UpdateRequest};

/// A template added to a project: the history before, and the apply's request as an update's.
pub(crate) struct Added<'a> {
    pub before: History,
    pub request: UpdateRequest<'a>,
}

/// A template added at the pin its request chose (`choose_pin`), as the lock records it.
pub(crate) struct AddedAt<'a> {
    pub added: Added<'a>,
    pub template: AppliedTemplate,
}

/// The plan of adding `added.request.template` after the project's templates, `added.before`
/// (one or more), every template moved to the request's commit. The caller checked that the
/// template is not listed yet.
#[cfg_attr(not(test), allow(dead_code))] // as `plan_applying`, its only caller
pub(crate) fn plan_added(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added: Added,
) -> Result<UpdatePlan, ApplyError> {
    let recording = Recording::Added;
    plan_recorded(library, project, Recorded { added, recording })
}

/// `plan_added` with the new template at its pin and the others at the pins they have; the
/// caller checked every version pin the project records against its release.
pub(crate) fn plan_added_at(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    added_at: AddedAt,
) -> Result<UpdatePlan, ApplyError> {
    let AddedAt { added, template } = added_at;
    let mut pins = added.before.templates.clone();
    pins.push(template);
    let chosen = Chosen {
        pins,
        downgrades: Vec::new(),
    };
    let recording = Recording::Update(chosen);
    plan_recorded(library, project, Recorded { added, recording })
}

/// An added template and how the plan records the whole's pins.
struct Recorded<'a> {
    added: Added<'a>,
    recording: Recording,
}

fn plan_recorded(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    recorded: Recorded,
) -> Result<UpdatePlan, ApplyError> {
    let Recorded { added, recording } = recorded;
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
