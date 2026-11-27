//! A template's own state: never released, or changed since its latest version.

use super::released::ReleasedTemplate;
use super::LibraryWarning;
use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::release_plan::changed_since;

/// `Unreleased` for a template with no release, `Unversioned` when its files differ from the
/// latest version, and nothing otherwise.
pub(super) fn of(
    library: Library<'_>,
    template: &ReleasedTemplate,
) -> Result<Option<LibraryWarning>, LibraryError> {
    let name = template.name.to_string();
    let Some(latest) = template.releases.latest() else {
        return Ok(Some(LibraryWarning::Unreleased { template: name }));
    };
    if !changed_since(library, &template.name, latest)? {
        return Ok(None);
    }
    let latest = latest.version.clone();
    Ok(Some(LibraryWarning::Unversioned {
        template: name,
        latest,
    }))
}
