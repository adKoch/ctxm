//! Taking one template out of a project (REQ-009 §2.2, ADR-022 §2). With other templates left,
//! they are planned as one whole like an update, at their pin: files only the template wrote get
//! their originals back, or stay as the owner left them and are no longer managed (REQ-009 §6.2:
//! the template always leaves), shared files keep the others' parts and the owner's edits. The
//! last template is unapplied as before, without the library.

use std::collections::BTreeMap;

use crate::history::{load_history, AppliedTemplate, History, ProjectFiles};
use crate::library::Library;
use crate::rendering::ProjectBuiltins;
use crate::update::{
    plan_taken_out, planning_failure, TakenOut, UpdateError, UpdatePlan, UpdateRequest,
};

use super::error::{unfilled_variables, UnapplyError};
use super::given_back::release;
use super::plan::UnapplyPlan;
use super::{plan_unapply, refuse_conflicted, UnapplyRequest};

/// A template to take out of a project.
#[derive(Debug, Clone, Copy)]
pub struct TakeOut<'a> {
    pub template: &'a str,
    /// Renders the templates left, as their update does.
    pub project: &'a ProjectBuiltins,
}

/// The plan of taking a template out.
#[derive(Debug)]
pub enum Unapplying {
    /// It was the project's last template: the unapply of every file of it.
    Last(UnapplyPlan),
    /// The templates left, planned as their update at their pin: shared files can be left
    /// conflicted, as an update leaves them.
    Others(UpdatePlan),
}

/// The plan of taking `request.template` out of the project, or the one reason it cannot be
/// planned. `library` must be at the pin of the templates left (`pin_after`); it is not read
/// when the template is the last. Nothing is written: the project is only read.
pub fn plan_unapplying(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &TakeOut,
) -> Result<Unapplying, UnapplyError> {
    let unapply = UnapplyRequest::Template(request.template);
    let before = unappliable_history(project, unapply)?;
    let Some(pin) = pin_after(&before, request.template).cloned() else {
        return Ok(Unapplying::Last(plan_unapply(
            project,
            unapply,
            request.project,
        )?));
    };
    let values = BTreeMap::new();
    let update = UpdateRequest {
        template: request.template,
        source: &pin.source,
        commit: &pin.commit,
        values: &values,
        project: request.project,
    };
    let out = TakenOut {
        before,
        request: update,
        give_back: release,
    };
    let plan = plan_taken_out(library, project, out)
        .map_err(|error| planning_error(request.template, error))?;
    Ok(Unapplying::Others(plan))
}

/// The history, when it lists the template and none of its files is left conflicted by an
/// update (as `plan_unapply` refuses them).
fn unappliable_history(
    project: &dyn ProjectFiles,
    unapply: UnapplyRequest,
) -> Result<History, UnapplyError> {
    let before = load_history(project)?.ok_or_else(|| unapply.not_found())?;
    refuse_conflicted(&unapply.select(&before)?)?;
    Ok(before)
}

/// The pin the templates left after `template` is taken out are planned at: that of the first
/// of them (an update or an added template moves every template to one pin). `None` when no
/// other template is left.
pub fn pin_after<'h>(history: &'h History, template: &str) -> Option<&'h AppliedTemplate> {
    let mut templates = history.templates.iter();
    templates.find(|applied| applied.name != template)
}

/// `plan_taken_out` looks up no template, so only a failure of the plan itself comes back. A
/// variable nothing fills once `template` is out was filled by its default, as the last plan
/// rendered at the same pin: that refusal says how to keep a value for it.
fn planning_error(template: &str, error: UpdateError) -> UnapplyError {
    let error = planning_failure(error);
    if unfilled_variables(&error).is_empty() {
        return UnapplyError::Plan(error);
    }
    let template = template.to_string();
    let error = Box::new(error);
    UnapplyError::DefaultLeaves { template, error }
}
