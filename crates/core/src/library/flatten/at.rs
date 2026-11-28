//! A template flattened at the version a caller names (`ctxm show <template>@<version>`, the
//! API's preview at a version), with the release it was read at: a caller that shows the commit
//! takes it from here, never from a second listing that could name another.

use std::ops::Deref;

use super::walk::Walk;
use crate::library::error::LibraryError;
use crate::library::flattened::Flattened;
use crate::library::handle::Library;
use crate::library::releases::Release;
use crate::library::version::TemplateReference;

/// What `flatten_at` read: the template flattened, and the release it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlattenedAt {
    pub flattened: Flattened,
    /// The release of the version the reference names; `None` for a reference without a
    /// version, read as the library is now.
    pub release: Option<Release>,
}

/// Reads as its `Flattened`, so a caller that only shows the entries needs no other name.
impl Deref for FlattenedAt {
    type Target = Flattened;

    fn deref(&self) -> &Flattened {
        &self.flattened
    }
}

/// Resolves the template `reference` names as at the release of its version, and everything it
/// brings as `flatten` reads a link with that version (REQ-010 §3); without a version, as
/// `flatten` does. `template` is the reference as written (`coding@2.0`). A version the
/// template has no release of is refused (`UnknownVersion`, linked from no template).
pub fn flatten_at(
    library: Library<'_>,
    reference: &TemplateReference,
) -> Result<FlattenedAt, LibraryError> {
    let mut walk = Walk::new(library);
    let part = walk.include_reference(reference)?;
    let flattened = Flattened {
        template: reference.to_string(),
        entries: part.entries,
        variables: part.variables,
    };
    Ok(FlattenedAt {
        flattened,
        release: release_read(walk),
    })
}

/// The release the walk read the named template at. Its layer is the last: every layer follows
/// the layers it links.
fn release_read(walk: Walk<'_>) -> Option<Release> {
    let named = walk.into_layers().pop()?;
    named.pin.release().cloned()
}
