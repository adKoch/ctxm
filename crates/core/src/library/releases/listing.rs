//! A template's releases in the order every list uses, and the library read at one of them:
//! the logic on top of the port, so no adapter orders releases or resolves a version.

use super::{Release, ReleaseStore};
use crate::library::paths::escaped;
use crate::library::store::{LibraryStore, StoreError};
use crate::library::version::Version;

/// The releases of one template, the latest first (REQ-010 A1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Releases {
    latest_first: Vec<Release>,
}

impl Releases {
    /// Reads the template's releases from the store and orders them.
    pub fn read(store: &dyn ReleaseStore, template: &str) -> Result<Self, StoreError> {
        let mut latest_first = store.list_releases(template)?;
        // A rank holds the version's text, so each is built once, not once per comparison.
        latest_first.sort_by_cached_key(Release::rank);
        Ok(Self { latest_first })
    }

    /// The first in the order, or `None` for a template never released.
    pub fn latest(&self) -> Option<&Release> {
        self.latest_first.first()
    }

    /// The release of the version as it is written: `2.1` does not find `2.1.0`.
    pub fn find(&self, version: &Version) -> Option<&Release> {
        self.latest_first
            .iter()
            .find(|release| &release.version == version)
    }

    /// Every release in the order.
    pub fn latest_first(&self) -> &[Release] {
        &self.latest_first
    }
}

/// The library as it was when the template's version was released, or `None` when the template
/// has no such version.
pub fn open_version<'a>(
    store: &'a dyn ReleaseStore,
    template: &str,
    version: &Version,
) -> Result<Option<Box<dyn LibraryStore + 'a>>, StoreError> {
    match Releases::read(store, template)?.find(version) {
        Some(release) => open_release(store, template, release).map(Some),
        None => Ok(None),
    }
}

/// A release whose commit the library does not hold is the store's failure: never a version
/// that does not exist, and never the library as it is now.
fn open_release<'a>(
    store: &'a dyn ReleaseStore,
    template: &str,
    release: &Release,
) -> Result<Box<dyn LibraryStore + 'a>, StoreError> {
    let opened = store.open_commit(&release.commit)?;
    opened.ok_or_else(|| lost_commit(template, release))
}

fn lost_commit(template: &str, release: &Release) -> StoreError {
    StoreError(format!(
        "`{}@{}` was released at the commit `{}`, which the library does not hold",
        escaped(template),
        release.version,
        escaped(&release.commit)
    ))
}
