//! A template's releases in the order every list uses, and the library read at one of them:
//! the logic on top of the port, so no adapter orders releases or resolves a version. Both
//! take the template as a `TemplateReference`, so its name was checked before the store sees
//! it.

use super::{Release, ReleaseStore};
use crate::library::paths::escaped;
use crate::library::store::{LibraryStore, StoreError};
use crate::library::version::{TemplateReference, Version};

/// The releases of one template, the latest first (REQ-010 A1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Releases {
    latest_first: Vec<Release>,
}

impl Releases {
    /// Reads the releases of the template the reference names, and orders them. A version the
    /// reference names plays no part: `coding@2.0` reads every release of `coding`.
    pub fn read(
        store: &dyn ReleaseStore,
        template: &TemplateReference,
    ) -> Result<Self, StoreError> {
        let mut latest_first = store.list_releases(template.name())?;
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
        find_written(&self.latest_first, version)
    }

    /// Every release in the order.
    pub fn latest_first(&self) -> &[Release] {
        &self.latest_first
    }
}

/// The library as it was when the referenced version was released, or `None` when the template
/// has no such version. A reference without a version names no release, so it is `None` too:
/// unreleased work is read from the library as it is now, which the caller holds.
pub fn open_version<'a>(
    store: &'a dyn ReleaseStore,
    release: &TemplateReference,
) -> Result<Option<Box<dyn LibraryStore + 'a>>, StoreError> {
    let Some(version) = release.version() else {
        return Ok(None);
    };
    // Finding one version needs no order, so the list is not sorted.
    let listed = store.list_releases(release.name())?;
    match find_written(&listed, version) {
        Some(found) => open_release(store, release, found).map(Some),
        None => Ok(None),
    }
}

fn find_written<'a>(releases: &'a [Release], version: &Version) -> Option<&'a Release> {
    releases.iter().find(|release| &release.version == version)
}

/// The library as it was at `release` of the template `reference` names. A release whose commit
/// the library does not hold is the store's failure: never a version that does not exist, and
/// never the library as it is now.
pub(crate) fn open_release<'a>(
    store: &'a dyn ReleaseStore,
    reference: &TemplateReference,
    release: &Release,
) -> Result<Box<dyn LibraryStore + 'a>, StoreError> {
    let opened = store.open_commit(&release.commit)?;
    let at_commit = opened.ok_or_else(|| lost_commit(reference, release))?;
    Ok(at_commit.library)
}

fn lost_commit(reference: &TemplateReference, release: &Release) -> StoreError {
    StoreError(format!(
        "`{}` was released at the commit `{}`, which the library no longer holds; restore that \
         commit from a copy of the library, since a released version is read only there",
        escaped(&reference.to_string()),
        escaped(&release.commit)
    ))
}
