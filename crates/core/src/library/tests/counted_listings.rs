//! A versions port that counts how it is asked to list releases: a store walks all its
//! releases for each answer (the git adapter: every tag), so the number of asks is the cost.

use std::cell::Cell;

use super::memory_library::MemoryLibrary;
use crate::library::{
    AllReleases, LibraryAtCommit, OpenCommitError, Release, ReleaseStore, StoreError,
};

/// The versions port of a `MemoryLibrary`, counting how it is asked for releases.
pub(crate) struct CountedListings<'l> {
    pub past: &'l MemoryLibrary,
    pub of_one_template: Cell<usize>,
    pub of_every_template: Cell<usize>,
}

impl<'l> CountedListings<'l> {
    pub(crate) fn of(past: &'l MemoryLibrary) -> Self {
        Self {
            past,
            of_one_template: Cell::new(0),
            of_every_template: Cell::new(0),
        }
    }

    /// The asks so far: for one template, then for every template.
    pub(crate) fn listings(&self) -> (usize, usize) {
        (self.of_one_template.get(), self.of_every_template.get())
    }
}

impl ReleaseStore for CountedListings<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.of_one_template.set(self.of_one_template.get() + 1);
        self.past.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.of_every_template.set(self.of_every_template.get() + 1);
        self.past.list_all_releases()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.past.open_commit(commit)
    }
}
