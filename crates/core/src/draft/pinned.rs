//! The pin a template added to a draft is held at (REQ-010 A1.3, A1.4, D7): chosen from what the
//! user named, and the template read at it, so a template the pin cannot read is refused before
//! the draft is stored, as an apply refuses it.

use crate::apply::{choose_pin, ApplyError};
use crate::history::TemplatePin;
use crate::library::{
    flatten_at, flatten_listed, Library, LibraryError, Listed, ReadFrom, TemplateReference,
};
use crate::update::UpdateTo;

/// The pin `to` names for `template`, which flattens there: a name the library lacks, a template
/// never released, a version or commit it lacks, and a template that does not read at the pin
/// are refused. Nothing is written.
pub fn pin_for_draft(
    library: Library<'_>,
    template: &str,
    to: &UpdateTo,
) -> Result<TemplatePin, ApplyError> {
    let pin = choose_pin(library, template, to)?;
    check_readable(library, template, &pin)?;
    Ok(pin)
}

/// The template flattened as the plan will read it at `pin`.
fn check_readable(
    library: Library<'_>,
    template: &str,
    pin: &TemplatePin,
) -> Result<(), ApplyError> {
    flatten_at_pin(library, template, pin).map_err(ApplyError::Library)
}

fn flatten_at_pin(
    library: Library<'_>,
    template: &str,
    pin: &TemplatePin,
) -> Result<(), LibraryError> {
    match pin {
        TemplatePin::Version { version, .. } => {
            let reference = TemplateReference::at(template, version.clone())?;
            flatten_at(library, &reference)?;
        }
        TemplatePin::Commit(commit) => {
            let from = ReadFrom::Commit(commit.clone());
            let listed = Listed {
                name: template.to_string(),
                from,
            };
            flatten_listed(library, &[listed])?;
        }
    }
    Ok(())
}
