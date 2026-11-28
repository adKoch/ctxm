//! Applying a template at the pin the caller names (REQ-010 A1.3, A1.4): its latest release
//! unless a version or a commit is named. The templates the project has keep the pins they have.

use crate::history::{check_version_pins, load_history, ProjectFiles};
use crate::library::Library;
use crate::update::{plan_added_pinned, Added, UpdateTo};

use super::pin::choose_pin;
use super::{applied_at, as_update, plan_apply_at, refuse_applied};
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
/// a template never released has no latest version and is refused (`NeverReleased`). Nothing is
/// written: the project is only read.
pub fn plan_applying_to(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    pinned: &PinnedApply,
) -> Result<Applying, ApplyError> {
    let request = &pinned.request;
    let pin = choose_pin(library, request.template, &pinned.to)?;
    let template = applied_at(request, pin);
    let Some(before) = load_history(project)?.filter(|history| !history.templates.is_empty())
    else {
        return Ok(Applying::First(plan_apply_at(
            library, project, request, template,
        )?));
    };
    refuse_applied(&before.templates, request.template)?;
    check_version_pins(library.releases, &before.templates)?;
    let added = Added {
        before,
        request: as_update(request),
    };
    Ok(Applying::Added(plan_added_pinned(
        library, project, added, template,
    )?))
}
