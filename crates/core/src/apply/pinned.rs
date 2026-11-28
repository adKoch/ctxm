//! Applying a template at the pin the caller names (REQ-010 A1.3, A1.4): its latest release
//! unless a version or a commit is named. The templates the project has keep the pins they have.

use crate::history::{
    check_version_pins, load_history, AppliedTemplate, ProjectFiles, TemplatePin,
};
use crate::library::Library;
use crate::update::{plan_added_at, Added, AddedAt, UpdateTo};

use super::pin::choose_pin;
use super::{as_update, plan_apply_at, refuse_applied};
use super::{ApplyError, ApplyRequest, Applying};

/// What to apply and at which pin. `request.commit` is the commit the library store is opened
/// at; the pin is chosen from the library's releases (`choose_pin`).
#[derive(Debug, Clone)]
pub struct PinnedApply<'a> {
    pub request: ApplyRequest<'a>,
    pub to: UpdateTo,
}

/// The plan of applying `pinned.request.template` at the pin `pinned.to` names, as the
/// project's first template or added after its others, or the one reason it cannot be applied:
/// a name the library does not hold is `UnknownTemplate`, and a template never released has no
/// latest version (`NeverReleased`). Nothing is written: the project is only read.
pub fn plan_applying_to(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    pinned: &PinnedApply,
) -> Result<Applying, ApplyError> {
    let request = pinned.request;
    let at = ApplyingAt::new(request, choose_pin(library, request.template, &pinned.to)?);
    let Some(before) = load_history(project)?.filter(|history| !history.templates.is_empty())
    else {
        return Ok(Applying::First(plan_apply_at(library, project, at)?));
    };
    refuse_applied(&before.templates, request.template)?;
    check_version_pins(library.releases, &before.templates)?;
    let added = Added {
        before,
        request: as_update(&request),
    };
    let template = at.template;
    let plan = plan_added_at(library, project, AddedAt { added, template })?;
    Ok(Applying::Added(plan))
}

/// A request and its template as the history records it at the pin chosen for it.
pub(super) struct ApplyingAt<'a> {
    pub request: ApplyRequest<'a>,
    pub template: AppliedTemplate,
}

impl<'a> ApplyingAt<'a> {
    pub fn new(request: ApplyRequest<'a>, pin: TemplatePin) -> Self {
        let template = AppliedTemplate {
            name: request.template.to_string(),
            source: request.source.to_string(),
            pin,
        };
        Self { request, template }
    }
}
