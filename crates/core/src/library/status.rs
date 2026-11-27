//! What a library says about its templates' versions (REQ-010 §2.5, f): a template never
//! released, a template whose files differ from its latest version, and a template that links a
//! version of another that is not its latest. The library half of the status warnings; nothing is
//! written. The page: `wiki/pages/core/library/versions/status.md`.

mod older_links;
mod release_state;
mod released;
mod warning;

pub use warning::LibraryWarning;

use super::error::LibraryError;
use super::handle::Library;

/// The warnings of every template of the library, templates in name order; for each, its release
/// state first, then the links to older versions, the linked template's name first and the
/// older version last. Fails as flattening would on a template whose `template.toml` or link is
/// refused, or when the store cannot be read: a status never skips a template silently.
pub fn library_warnings(library: Library<'_>) -> Result<Vec<LibraryWarning>, LibraryError> {
    let templates = released::read_all(library)?;
    let mut warnings = Vec::new();
    for template in &templates {
        warnings.extend(release_state::of(library, template)?);
        warnings.extend(older_links::of(library, template, &templates)?);
    }
    Ok(warnings)
}
