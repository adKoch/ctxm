//! The one handle a core function has on a library: its content and its releases, from one
//! adapter.

use super::releases::ReleaseStore;
use super::store::LibraryStore;

/// The two read ports of one library, passed together to every function that flattens a
/// template or builds its lineage, to the three readers of a flattened entry's fragments
/// (`apply::fragments::read`, `update::whole`'s `read_fragments`, `copy::fragments::copy_all`),
/// and to every caller on the way there. A reader opens each entry where it was read
/// (`FlatEntry::read_from`) and hands its helpers that `&dyn LibraryStore`. An entry point makes
/// it from its one adapter with `Library::of`; a store that overlays another (an unsaved
/// template, a copy) keeps the releases with `over`. A function that only reads content and
/// reaches none of these takes `&dyn LibraryStore`.
#[derive(Clone, Copy)]
pub struct Library<'a> {
    pub store: &'a dyn LibraryStore,
    pub releases: &'a dyn ReleaseStore,
}

impl<'a> Library<'a> {
    /// The adapter as both ports.
    pub fn of<Adapter: LibraryStore + ReleaseStore>(adapter: &'a Adapter) -> Self {
        Self {
            store: adapter,
            releases: adapter,
        }
    }

    /// The same releases, over another view of the content.
    pub fn over(self, store: &'a dyn LibraryStore) -> Self {
        Self { store, ..self }
    }
}
