//! The pin a template added to the draft is held at (REQ-010 A1.3, A1.4, D7): chosen by the core
//! from the user's words, and the template read at it, so a template the pin cannot read is
//! refused before the draft is stored, as `apply` refuses it (`Named::refused`).

use ctxm_core::apply::ApplyError;
use ctxm_core::history::TemplatePin;
use ctxm_core::library::{
    flatten_at, flatten_listed, Library, LibraryError, Listed, ReadFrom, TemplateReference,
};
use ctxm_library_git::GitLibrary;

use crate::commands::named::Named;
use crate::error::CliError;

/// The pin the core chooses for `named`, with the template read at it.
pub fn chosen(library: &GitLibrary, named: &Named) -> Result<TemplatePin, CliError> {
    let pin = named.chosen_pin(library)?;
    check_readable(library, &named.name, &pin)
        .map_err(|error| named.refused(&ApplyError::Library(error)))?;
    Ok(pin)
}

/// The template flattened as the plan will read it at `pin`.
fn check_readable(library: &GitLibrary, name: &str, pin: &TemplatePin) -> Result<(), LibraryError> {
    let library = Library::of(library);
    match pin {
        TemplatePin::Version { version, .. } => {
            let reference = TemplateReference::at(name, version.clone())?;
            flatten_at(library, &reference)?;
        }
        TemplatePin::Commit(commit) => {
            let from = ReadFrom::Commit(commit.clone());
            let listed = Listed {
                name: name.to_string(),
                from,
            };
            flatten_listed(library, &[listed])?;
        }
    }
    Ok(())
}
