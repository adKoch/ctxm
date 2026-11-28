//! A template's releases in the order every list uses, and the library read at one of them:
//! the logic on top of the port, so no adapter orders releases or resolves a version. Each
//! takes the template as a checked type, a `TemplateReference` or a `TemplateName`, so its
//! name was checked before the store sees it. `Releases::read` and `Releases::of_template`
//! list the same releases; only the second reads a name holding `@` as a whole.

use super::{LibraryAtCommit, OpenCommitError, Release, ReleaseStore, TemplateName};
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
        Self::ordered(store, template.name())
    }

    /// Reads the releases of a template named on its own, as a whole: `team@2.0` is the
    /// template `team@2.0`, whose releases are `team@2.0@1.1` and the like.
    pub fn of_template(
        store: &dyn ReleaseStore,
        template: &TemplateName,
    ) -> Result<Self, StoreError> {
        Self::ordered(store, template.as_str())
    }

    fn ordered(store: &dyn ReleaseStore, name: &str) -> Result<Self, StoreError> {
        let mut latest_first = store.list_releases(name)?;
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
    reference: &TemplateReference,
) -> Result<Option<Box<dyn LibraryStore + 'a>>, StoreError> {
    match find_release(store, reference)? {
        Some(release) => open_release(store, reference, &release).map(Some),
        None => Ok(None),
    }
}

/// The release of the version the reference names, opening nothing; `None` when the template
/// has no such version, or the reference names no version.
pub(crate) fn find_release(
    store: &dyn ReleaseStore,
    reference: &TemplateReference,
) -> Result<Option<Release>, StoreError> {
    let Some(version) = reference.version() else {
        return Ok(None);
    };
    // Finding one version needs no order, so the list is not sorted.
    let listed = store.list_releases(reference.name())?;
    Ok(find_written(&listed, version).cloned())
}

fn find_written<'a>(releases: &'a [Release], version: &Version) -> Option<&'a Release> {
    releases.iter().find(|release| &release.version == version)
}

/// The library as it was at `release` of the template `reference` names. A release whose commit
/// the library does not hold is the store's failure: never a version that does not exist, and
/// never the library as it is now.
pub fn open_release<'a>(
    store: &'a dyn ReleaseStore,
    reference: &TemplateReference,
    release: &Release,
) -> Result<Box<dyn LibraryStore + 'a>, StoreError> {
    let opened = store.open_commit(&release.commit).map_err(unopened)?;
    let at_commit = opened.ok_or_else(|| lost_commit(reference, release))?;
    Ok(at_commit.library)
}

/// The library as it was at the commit a project pinned a template to. A commit the library
/// does not hold is the store's failure, never the library as it is now.
pub(crate) fn open_commit_pinned<'a>(
    store: &'a dyn ReleaseStore,
    commit: &str,
) -> Result<Box<dyn LibraryStore + 'a>, StoreError> {
    Ok(opened_pinned(store, commit)?.library)
}

/// The full id, in lower case, of the commit a project pinned a template to, as the store holds it,
/// however the pin was written: an abbreviation or capitals read as the commit they name, so one
/// commit is one layer. A commit the library does not hold is the store's failure.
pub(crate) fn full_commit_id(store: &dyn ReleaseStore, commit: &str) -> Result<String, StoreError> {
    Ok(opened_pinned(store, commit)?.commit)
}

fn opened_pinned<'a>(
    store: &'a dyn ReleaseStore,
    commit: &str,
) -> Result<LibraryAtCommit<'a>, StoreError> {
    let opened = store.open_commit(commit).map_err(unopened)?;
    opened.ok_or_else(|| missing_commit(commit))
}

fn missing_commit(commit: &str) -> StoreError {
    StoreError(format!(
        "the library holds no commit `{}`, which a template of the project is pinned to; \
         restore it from a copy of the library",
        escaped(commit)
    ))
}

/// A commit the store could not open, as the store's failure in its words. A release names its
/// commit by the full id, which fits one commit at most, so an ambiguous one there means the store
/// failed; a project's pin can be a hand-written abbreviation that fits several commits, and the
/// refusal names it.
fn unopened(error: OpenCommitError) -> StoreError {
    match error {
        OpenCommitError::Store(error) => error,
        ambiguous @ OpenCommitError::Ambiguous { .. } => StoreError(ambiguous.to_string()),
    }
}

fn lost_commit(reference: &TemplateReference, release: &Release) -> StoreError {
    StoreError(format!(
        "`{}` was released at the commit `{}`, which the library no longer holds; restore that \
         commit from a copy of the library, since a released version is read only there",
        escaped(&reference.to_string()),
        escaped(&release.commit)
    ))
}
