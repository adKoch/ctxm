//! The pin a template instance added to a draft is held at (REQ-010 A1.3, A1.4, D7; REQ-014 §2–3):
//! chosen from what the user named, and the template (and presets) read at it, so an unreadable
//! template or preset is refused before the draft is stored, as an apply refuses it.

use crate::apply::render_instance::resolve_presets;
use crate::apply::{choose_pin, ApplyError};
use crate::history::{TemplateInstance, TemplatePin};
use crate::library::{
    check_preset_list, flatten_at, flatten_listed, Library, LibraryError, Listed, ReadFrom,
    TemplateReference,
};
use crate::update::UpdateTo;

/// The pin `to` names for plain `template`, which flattens there. Nothing is written.
pub fn pin_for_draft(
    library: Library<'_>,
    template: &str,
    to: &UpdateTo,
) -> Result<TemplatePin, ApplyError> {
    pin_instance_for_draft(library, &TemplateInstance::plain(template), to)
}

/// Like `pin_for_draft`, also validating and resolving `instance.presets` at the chosen pin when
/// non-empty.
pub fn pin_instance_for_draft(
    library: Library<'_>,
    instance: &TemplateInstance,
    to: &UpdateTo,
) -> Result<TemplatePin, ApplyError> {
    if !instance.presets.is_empty() {
        check_preset_list(&instance.presets)?;
    }
    let pin = choose_pin(library, &instance.template, to)?;
    check_readable(library, instance, &pin)?;
    Ok(pin)
}

/// The instance flattened (and presets resolved) as the plan will read it at `pin`.
fn check_readable(
    library: Library<'_>,
    instance: &TemplateInstance,
    pin: &TemplatePin,
) -> Result<(), ApplyError> {
    let from = flatten_at_pin(library, &instance.template, pin).map_err(ApplyError::Library)?;
    let listed = Listed {
        name: instance.template.clone(),
        from,
    };
    resolve_presets(library, &listed, &instance.presets)?;
    Ok(())
}

fn flatten_at_pin(
    library: Library<'_>,
    template: &str,
    pin: &TemplatePin,
) -> Result<ReadFrom, LibraryError> {
    match pin {
        TemplatePin::Version { version, .. } => {
            let reference = TemplateReference::at(template, version.clone())?;
            flatten_at(library, &reference)?;
            ReadFrom::at_version(library.releases, template, version)
        }
        TemplatePin::Commit(commit) => {
            let from = ReadFrom::Commit(commit.clone());
            let listed = Listed {
                name: template.to_string(),
                from: from.clone(),
            };
            flatten_listed(library, &[listed])?;
            Ok(from)
        }
    }
}
