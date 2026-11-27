//! The library as a core function reads it: its content and its releases, from one adapter.

use super::releases::ReleaseStore;
use super::store::LibraryStore;

/// The two read ports of one library, passed together where a function flattens a template or
/// reads a flattened entry. An entry point makes it from its one adapter with `Library::of`; a
/// store that overlays another (an unsaved template, a copy) keeps the releases with `over`.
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
