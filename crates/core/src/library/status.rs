//! What a library says about its templates' versions (REQ-010 §2.5, f): a template never
//! released, a template whose files differ from its latest version, a template that links a
//! version of another that is not its latest, and a template the status cannot read. The library
//! half of the status warnings; nothing is written. The page:
//! `wiki/pages/core/library/versions/status.md`.

mod older_links;
mod release_state;
mod template_releases;
mod unreadable;
mod warning;

pub use warning::{ChangeSinceLatest, LibraryWarning};

use super::error::LibraryError;
use super::handle::Library;
use super::releases::ListedOnce;
use template_releases::TemplateReleases;

/// The warnings of every template of the library, templates in name order; for each, its release
/// state first, then the links to older versions, the linked template's name first and the
/// older version last.
///
/// A template it cannot read is listed as `Unreadable` alone, and the others follow: a
/// `template.toml` that is not a valid template (as it is now, or at its latest release), or a
/// link whose name is refused. A link to a missing version or template, or one that cannot be
/// written as a version, is no failure. A store that cannot be read (a release whose commit is
/// lost included) and a template name the store gives that is refused end the status.
///
/// The store lists its releases once for the whole status (`ListedOnce`), whatever the number of
/// templates and links.
pub fn library_warnings(library: Library<'_>) -> Result<Vec<LibraryWarning>, LibraryError> {
    let listed = ListedOnce::of(library.releases);
    warnings_listed(Library {
        releases: &listed,
        ..library
    })
}

/// The warnings of every template, each question about releases asked of `library.releases`.
fn warnings_listed(library: Library<'_>) -> Result<Vec<LibraryWarning>, LibraryError> {
    let templates = template_releases::read_all(library)?;
    let mut warnings = Vec::new();
    for template in &templates {
        match warnings_of(library, template, &templates) {
            Ok(found) => warnings.extend(found),
            Err(error) => warnings.push(unreadable::listed(template, error)?),
        }
    }
    Ok(warnings)
}

/// One template's warnings: its release state, then its links to older versions.
fn warnings_of(
    library: Library<'_>,
    template: &TemplateReleases,
    templates: &[TemplateReleases],
) -> Result<Vec<LibraryWarning>, LibraryError> {
    let mut found = Vec::from_iter(release_state::warning_of(library, template)?);
    found.extend(older_links::warnings_of(library, template, templates)?);
    Ok(found)
}
