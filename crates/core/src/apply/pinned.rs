//! Applying a template instance at the pin the caller names (REQ-010 A1.3, A1.4; REQ-014 §2–3):
//! its latest release unless a version or a commit is named. The instances the project has keep
//! the pins they have.

use std::collections::BTreeMap;

use crate::history::{
    check_version_pins, load_history, AppliedTemplate, ProjectFiles, TemplatePin,
};
use crate::library::{check_preset_list, Library};
use crate::update::{plan_added_at, Added, AddedAt, UpdateTo};

use super::pin::choose_pin;
use super::{as_update, check_value_names, plan_apply_at, refuse_applied};
use super::{ApplyError, ApplyRequest, Applying};

/// What to apply and at which pin. `request.commit` is the commit the library store is opened
/// at; the pin is chosen from the library's releases (`choose_pin`).
#[derive(Debug, Clone)]
pub struct PinnedApply<'a> {
    pub request: ApplyRequest<'a>,
    pub to: UpdateTo,
    /// Ordered preset names for this instance; empty for a plain instance.
    pub presets: Vec<String>,
    /// Instance-scoped variable values (win over project-wide `request.values`).
    pub instance_values: BTreeMap<String, String>,
}

impl<'a> PinnedApply<'a> {
    /// A plain apply with no presets and no instance-scoped values.
    pub fn plain(request: ApplyRequest<'a>, to: UpdateTo) -> Self {
        Self {
            request,
            to,
            presets: Vec::new(),
            instance_values: BTreeMap::new(),
        }
    }
}

/// The plan of applying `pinned.request.template` (with `pinned.presets`) at the pin `pinned.to`
/// names, as the project's first instance or added after its others, or the one reason it cannot
/// be applied. Nothing is written: the project is only read.
pub fn plan_applying_to(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    pinned: &PinnedApply,
) -> Result<Applying, ApplyError> {
    let request = pinned.request;
    if !pinned.presets.is_empty() {
        check_preset_list(&pinned.presets)?;
    }
    check_value_names(&pinned.instance_values)?;
    let pin = choose_pin(library, request.template, &pinned.to)?;
    let at = ApplyingAt::new(pinned, pin);
    let Some(before) = load_history(project)?.filter(|history| !history.templates.is_empty())
    else {
        return Ok(Applying::First(plan_apply_at(library, project, at)?));
    };
    refuse_applied(&before.templates, &at.template.instance())?;
    check_version_pins(library.releases, &before.templates)?;
    let added = Added {
        before,
        request: as_update(&request),
    };
    let template = at.template;
    let plan = plan_added_at(library, project, AddedAt { added, template })?;
    Ok(Applying::Added(plan))
}

/// A request and its template instance as the history records it at the pin chosen for it.
pub(super) struct ApplyingAt<'a> {
    pub request: ApplyRequest<'a>,
    pub template: AppliedTemplate,
}

impl<'a> ApplyingAt<'a> {
    pub fn new(pinned: &PinnedApply<'a>, pin: TemplatePin) -> Self {
        let request = pinned.request;
        let template = AppliedTemplate {
            name: request.template.to_string(),
            source: request.source.to_string(),
            pin,
            presets: pinned.presets.clone(),
            values: pinned.instance_values.clone(),
        };
        Self { request, template }
    }
}
