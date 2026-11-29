//! A library's releases listed once, for a caller that asks about many templates: the library
//! status asks for every template and every link, and a store walks all its releases for each
//! answer (the git adapter: every tag). Behind this, the store is read once, and only when the
//! first question comes. The page: `wiki/pages/core/library/versions/port/listing-all.md`.

use std::cell::OnceCell;

use super::{AllReleases, LibraryAtCommit, OpenCommitError, Release, ReleaseStore};
use crate::library::handle::Library;
use crate::library::store::StoreError;

/// What `read` answers of `library` with its releases listed once: for one read that asks about
/// many templates, so the store walks its releases once, not once per template.
pub(crate) fn read_listed_once<T>(library: Library<'_>, read: impl FnOnce(Library<'_>) -> T) -> T {
    let listed = ListedOnce::of(library.releases);
    read(Library {
        releases: &listed,
        ..library
    })
}

/// The versions port of `store`, answering every listing from one `list_all_releases`. Each
/// template gets what the store's own `list_releases` would answer, its error included; a
/// commit is opened by the store as ever. It lives for one read of the library: a release
/// stored after the first listing is not seen.
pub(crate) struct ListedOnce<'a> {
    store: &'a dyn ReleaseStore,
    listed: OnceCell<Result<AllReleases, StoreError>>,
}

impl<'a> ListedOnce<'a> {
    pub(crate) fn of(store: &'a dyn ReleaseStore) -> Self {
        Self {
            store,
            listed: OnceCell::new(),
        }
    }

    /// The one listing, read from the store when first asked for.
    fn listed(&self) -> Result<&AllReleases, StoreError> {
        let listed = self.listed.get_or_init(|| self.store.list_all_releases());
        listed.as_ref().map_err(StoreError::clone)
    }
}

impl ReleaseStore for ListedOnce<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.listed()?.of(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.listed().cloned()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.store.open_commit(commit)
    }
}
