//! A template the status cannot read: listed, and the status goes on with the others (the
//! owner's answer to Q-O18, "List and go on"). A store that cannot be read still ends it.

use super::template_releases::TemplateReleases;
use super::LibraryWarning;
use crate::library::error::LibraryError;

/// The template listed as unreadable when the error is its own `template.toml` (invalid TOML,
/// an entry or a variable it refuses, a refused link name); any other error is passed on.
pub(super) fn listed(
    template: &TemplateReleases,
    error: LibraryError,
) -> Result<LibraryWarning, LibraryError> {
    match error {
        LibraryError::Unreadable { .. }
        | LibraryError::InvalidEntry { .. }
        | LibraryError::InvalidVariable { .. }
        | LibraryError::UnsupportedFormat { .. }
        | LibraryError::InvalidPresetName { .. } => Ok(LibraryWarning::Unreadable {
            template: template.name.to_string(),
            error,
        }),
        other => Err(other),
    }
}
