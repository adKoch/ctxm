//! Where each template of a whole is read: at the pin the plan records for it (REQ-010 §2.6), so
//! a template left at a version or a commit is not read as the library is now.

use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::{Library, LibraryError, Listed, ReadFrom};

/// `templates` in order, each with the state of the library its pin names. The library is
/// opened at `opened`: a template pinned to that commit is read from it, as the caller holds it.
pub(super) fn listed_at(
    library: Library<'_>,
    templates: &[AppliedTemplate],
    opened: &str,
) -> Result<Vec<Listed>, LibraryError> {
    let read = |template: &AppliedTemplate| {
        let from = read_from(library, template, opened)?;
        Ok(Listed {
            name: template.name.clone(),
            from,
        })
    };
    templates.iter().map(read).collect()
}

/// A version is read at its release even when the release is the opened commit: a link to the
/// same version reads it there too, so the two are one layer, never two layers of one version.
fn read_from(
    library: Library<'_>,
    template: &AppliedTemplate,
    opened: &str,
) -> Result<ReadFrom, LibraryError> {
    match &template.pin {
        TemplatePin::Version { version, .. } => {
            ReadFrom::at_version(library.releases, &template.name, version)
        }
        TemplatePin::Commit(commit) if commit.eq_ignore_ascii_case(opened) => Ok(ReadFrom::Now),
        TemplatePin::Commit(commit) => Ok(ReadFrom::Commit(commit.clone())),
    }
}
