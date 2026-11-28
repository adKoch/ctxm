//! Where each template of a project is read: at its pin, as the lock records it.

use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::{Library, LibraryError, Listed, ReadFrom};

/// `templates` in order, each read at its pin. A commit pin is read as that commit, even when
/// it is the commit the library is opened at, so a version released there is the same layer
/// (`LayerKey` keys by commit) and the project's clash names a commit, never "now" (A1.4).
pub(super) fn listed(
    library: Library<'_>,
    templates: &[AppliedTemplate],
) -> Result<Vec<Listed>, LibraryError> {
    templates
        .iter()
        .map(|template| read(library, template))
        .collect()
}

fn read(library: Library<'_>, template: &AppliedTemplate) -> Result<Listed, LibraryError> {
    let from = match &template.pin {
        TemplatePin::Version { version, .. } => {
            ReadFrom::at_version(library.releases, &template.name, version)?
        }
        TemplatePin::Commit(commit) => ReadFrom::Commit(commit.to_ascii_lowercase()),
    };
    Ok(Listed {
        name: template.name.clone(),
        from,
    })
}
