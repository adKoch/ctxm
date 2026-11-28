//! Taking one template out of a project (REQ-009 §2.2, ADR-022 §2). With other templates left,
//! they are planned as one whole like an update, at their pin: files only the template wrote get
//! their originals back, or stay as the owner left them and are no longer managed (REQ-009 §6.2:
//! the template always leaves), shared files keep the others' parts and the owner's edits. The
//! last template is unapplied as before, without the library.

use std::collections::BTreeMap;
use std::slice;

use crate::apply::ApplyError;
use crate::history::{check_version_pins, load_history, AppliedTemplate, History, ProjectFiles};
use crate::library::{flatten_listed, Library};
use crate::rendering::ProjectBuiltins;
use crate::update::{listed_at, plan_taken_out, TakenOut, UpdatePlan, UpdateRequest};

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
/// when the template is the last. A template left that is pinned to a version is checked against
/// the version's release first (`check_version_pins`). Nothing is written: the project is only
/// read.
pub fn plan_unapplying(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &TakeOut,
) -> Result<Unapplying, UnapplyError> {
    let unapply = UnapplyRequest::Template(request.template);
    let before = unappliable_history(project, unapply)?;
    let others = templates_left(&before, request.template);
    let Some(first_left) = others.first() else {
        return plan_unapply(project, unapply, request.project).map(Unapplying::Last);
    };
    check_version_pins(library.releases, &others).map_err(UnapplyError::Pin)?;
    let leaving = read_leaving(&before, request.template, first_left);
    let values = BTreeMap::new();
    let out = TakenOut {
        request: update_request(request, first_left, &values),
        before,
        give_back: release,
    };
    let plan = plan_taken_out(library, project, out)
        .map_err(|error| planning_error(library, &leaving, error))?;
    Ok(Unapplying::Others(plan))
}

/// The update of the templates left, read at the pin of the first of them (`pin_after`).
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
/// of them, the library being opened at its commit; each of the others is read at its own pin.
/// `None` when no other template is left.
pub fn pin_after<'h>(history: &'h History, template: &str) -> Option<&'h AppliedTemplate> {
    let mut templates = history.templates.iter();
    templates.find(|applied| applied.name != template)
}

/// The templates of `history` but `template`, in its order: the templates left once it is out.
fn templates_left(history: &History, template: &str) -> Vec<AppliedTemplate> {
    let others = history
        .templates
        .iter()
        .filter(|applied| applied.name != template);
    others.cloned().collect()
}

/// The template taken out, with the pin the project records for it, and the commit the library
/// is opened at for the templates left (`pin_after`).
struct Leaving<'a> {
    name: &'a str,
    /// The history's record of it; the caller checked the history lists the template, and a
    /// defaults lookup that finds none gives no defaults.
    template: Option<AppliedTemplate>,
    opened: &'a str,
}

/// The template `name` as `history` records it, read beside `first_left`.
fn read_leaving<'a>(
    history: &History,
    name: &'a str,
    first_left: &'a AppliedTemplate,
) -> Leaving<'a> {
    let mut templates = history.templates.iter();
    Leaving {
        name,
        template: templates.find(|applied| applied.name == name).cloned(),
        opened: first_left.pin.commit(),
    }
}

/// A failure of planning the templates left. A variable nothing fills once the template is out
/// was filled by its default, as the last plan read the template at its own pin: that refusal
/// says how to keep a value for it, and the default that keeps the text as rendered.
fn planning_error(library: Library<'_>, leaving: &Leaving, error: ApplyError) -> UnapplyError {
    let unfilled = unfilled_variables(&error);
    if unfilled.is_empty() {
        return UnapplyError::Plan(error);
    }
    UnapplyError::DefaultLeaves {
        template: leaving.name.to_string(),
        defaults: defaults_of(library, leaving, &unfilled),
        error: Box::new(error),
    }
}

/// The default the leaving template gives each of `names`, read at its own pin: the templates
/// left may be pinned where its default differs. A name it declares none for is left out, and so
/// is every name when the template cannot be read there (the advice still stands without them).
fn defaults_of(
    library: Library<'_>,
    leaving: &Leaving,
    names: &[String],
) -> BTreeMap<String, String> {
    let Some(template) = &leaving.template else {
        return BTreeMap::new();
    };
    let at_its_pin = listed_at(library, slice::from_ref(template), leaving.opened);
    let Ok(flattened) = at_its_pin.and_then(|listed| flatten_listed(library, &listed)) else {
        return BTreeMap::new();
    };
    names
        .iter()
        .filter_map(|name| Some((name.clone(), flattened.variables.get(name)?.clone())))
        .collect()
}
