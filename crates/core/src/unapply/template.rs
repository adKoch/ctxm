//! Taking one template instance out of a project (REQ-009 §2.2, ADR-022 §2, REQ-014 §3). With
//! other instances left, they are planned as one whole like an update, at their pins: files only
//! the leaving instance wrote are given back, shared files keep the others' parts and the owner's
//! edits. The last instance is unapplied as before, without the library.

use std::collections::BTreeMap;
use std::slice;

use crate::apply::ApplyError;
use crate::history::{
    check_version_pins, load_history, AppliedTemplate, History, ProjectFiles, TemplateInstance,
};
use crate::library::{flatten_listed, Library};
use crate::rendering::ProjectBuiltins;
use crate::update::{listed_at, plan_taken_out, TakenOut, UpdatePlan, UpdateRequest};

use super::error::{unfilled_variables, UnapplyError};
use super::given_back::release;
use super::plan::UnapplyPlan;
use super::{plan_unapply, refuse_conflicted, UnapplyRequest};

/// A template instance to take out of a project.
#[derive(Debug, Clone, Copy)]
pub struct TakeOut<'a> {
    pub template: &'a str,
    /// Ordered presets of the instance to take out; empty targets the plain instance.
    pub presets: &'a [String],
    /// Renders the templates left, as their update does.
    pub project: &'a ProjectBuiltins,
}

impl<'a> TakeOut<'a> {
    /// A plain template instance to take out (no presets).
    pub fn plain(template: &'a str, project: &'a ProjectBuiltins) -> Self {
        Self {
            template,
            presets: &[],
            project,
        }
    }

    pub fn instance(&self) -> TemplateInstance {
        TemplateInstance::new(self.template, self.presets.to_vec())
    }
}

/// The plan of taking a template instance out.
#[derive(Debug)]
pub enum Unapplying {
    /// It was the project's last instance: the unapply of every file of it.
    Last(UnapplyPlan),
    /// The instances left, planned as their update at their pins: shared files can be left
    /// conflicted, as an update leaves them.
    Others(UpdatePlan),
}

/// The plan of taking `request` out of the project, or the one reason it cannot be planned.
/// `library` must be at the pin of the templates left (`pin_after_instance`); it is not read when
/// the instance is the last. Nothing is written: the project is only read.
pub fn plan_unapplying(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &TakeOut,
) -> Result<Unapplying, UnapplyError> {
    let target = request.instance();
    let unapply = UnapplyRequest::Instance(&target);
    let before = unappliable_history(project, unapply)?;
    let others = templates_left(&before, &target);
    let Some(first_left) = others.first() else {
        return plan_unapply(project, unapply, request.project).map(Unapplying::Last);
    };
    check_version_pins(library.releases, &others).map_err(UnapplyError::Pin)?;
    let leaving = read_leaving(&before, &target, first_left);
    let values = BTreeMap::new();
    let out = TakenOut {
        target,
        request: update_request(request, first_left, &values),
        before,
        give_back: release,
    };
    let plan = plan_taken_out(library, project, out)
        .map_err(|error| planning_error(library, &leaving, error))?;
    Ok(Unapplying::Others(plan))
}

/// The update of the templates left, read at the pin of the first of them (`pin_after_instance`).
fn update_request<'a>(
    request: &TakeOut<'a>,
    first_left: &'a AppliedTemplate,
    values: &'a BTreeMap<String, String>,
) -> UpdateRequest<'a> {
    UpdateRequest {
        template: request.template,
        source: &first_left.source,
        commit: first_left.pin.commit(),
        values,
        project: request.project,
    }
}

/// The history, when it lists the instance and none of its files is left conflicted by an update.
fn unappliable_history(
    project: &dyn ProjectFiles,
    unapply: UnapplyRequest,
) -> Result<History, UnapplyError> {
    let before = load_history(project)?.ok_or_else(|| unapply.not_found())?;
    refuse_conflicted(&unapply.select(&before)?)?;
    Ok(before)
}

/// The pin the templates left after plain `template` is taken out are planned at.
pub fn pin_after<'h>(history: &'h History, template: &str) -> Option<&'h AppliedTemplate> {
    pin_after_instance(history, &TemplateInstance::plain(template))
}

/// The pin the templates left after `target` is taken out are planned at: that of the first of
/// them, the library being opened at its commit; each of the others is read at its own pin.
/// `None` when no other instance is left.
pub fn pin_after_instance<'h>(
    history: &'h History,
    target: &TemplateInstance,
) -> Option<&'h AppliedTemplate> {
    history
        .templates
        .iter()
        .find(|applied| !applied.matches_instance(target))
}

/// The instances of `history` except `target`, in project order.
fn templates_left(history: &History, target: &TemplateInstance) -> Vec<AppliedTemplate> {
    history
        .templates
        .iter()
        .filter(|applied| !applied.matches_instance(target))
        .cloned()
        .collect()
}

/// The instance taken out, as the project records it, and the commit the library is opened at
/// for the instances left (`pin_after_instance`).
struct Leaving<'a> {
    template: AppliedTemplate,
    opened: &'a str,
}

fn read_leaving<'a>(
    history: &History,
    target: &TemplateInstance,
    first_left: &'a AppliedTemplate,
) -> Leaving<'a> {
    let template = history
        .templates
        .iter()
        .find(|applied| applied.matches_instance(target))
        .cloned();
    Leaving {
        template: template
            .expect("`unappliable_history` refused an instance the history does not list"),
        opened: first_left.pin.commit(),
    }
}

fn planning_error(library: Library<'_>, leaving: &Leaving, error: ApplyError) -> UnapplyError {
    let unfilled = unfilled_variables(&error);
    if unfilled.is_empty() {
        return UnapplyError::Plan(error);
    }
    UnapplyError::DefaultLeaves {
        template: leaving.template.label(),
        defaults: defaults_of(library, leaving, &unfilled),
        error: Box::new(error),
    }
}

fn defaults_of(
    library: Library<'_>,
    leaving: &Leaving,
    names: &[String],
) -> BTreeMap<String, String> {
    let at_its_pin = listed_at(library, slice::from_ref(&leaving.template), leaving.opened);
    let Ok(flattened) = at_its_pin.and_then(|listed| flatten_listed(library, &listed)) else {
        return BTreeMap::new();
    };
    names
        .iter()
        .filter_map(|name| Some((name.clone(), flattened.variables.get(name)?.clone())))
        .collect()
}
