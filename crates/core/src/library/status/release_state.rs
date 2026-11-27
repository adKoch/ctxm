//! A template's own state: never released, or changed since its latest version.

use super::template_releases::TemplateReleases;
use super::warning::ChangeSinceLatest;
use super::LibraryWarning;
use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::release_plan::{changed_since, only_links_moved};

/// `Unreleased` for a template with no release, `Unversioned` when its files differ from the
/// latest version, saying whether only its links without a version moved, and nothing
/// otherwise.
pub(super) fn warning_of(
    library: Library<'_>,
    template: &TemplateReleases,
) -> Result<Option<LibraryWarning>, LibraryError> {
    let name = template.name.to_string();
    let Some(latest) = template.releases.latest() else {
        return Ok(Some(LibraryWarning::Unreleased { template: name }));
    };
    if !changed_since(library, &template.name, latest)? {
        return Ok(None);
    }
    let change = match only_links_moved(library, &template.name, latest)? {
        true => ChangeSinceLatest::NewerLinks,
        false => ChangeSinceLatest::Edited,
    };
    Ok(Some(LibraryWarning::Unversioned {
        template: name,
        latest: latest.version.clone(),
        change,
    }))
}
