//! The read side of the versions port (REQ-010) over git tags: `ReleaseStore` on `GitLibrary`,
//! so an entry point passes its one adapter as the library and as its releases.
//!
//! A release is the tag `<template>@<version>`. Tag names and what they point to are input from
//! outside: any git user of the library can make, move or forge one. So a name is read only by
//! the core's grammar (`TemplateReference::parse`) and compared as written, case included
//! (`Coding@9.0` is no release of `coding`). A tag whose name git's rules for a tag refuse is no
//! release either: ctxm never makes one (`write/release/naming.rs`). A tag that is no release is
//! left out before it is read and never repaired, and a release that marks no commit is an error
//! (`tag.rs`, `loose.rs`). The tags are the repository's, whatever commit the library is pinned to.
//! One template's releases and every template's come from the same reading of the tags
//! (`listing.rs`).
//! The page: `wiki/pages/core/library/versions/port/git-adapter.md`.

mod listing;
mod loose;
mod tag;

pub(crate) use loose::tag_files;

use ctxm_core::library::{
    AllReleases, LibraryAtCommit, OpenCommitError, Release, ReleaseStore, StoreError,
    TemplateReference, Version,
};
use git2::Tag;

use crate::library::GitLibrary;
use crate::library_at::LibraryAt;
use crate::pin::{self, PinProblem};
use crate::tree::failure;
use listing::Asked;

/// What a failure to list the tags is about, in place of a path.
pub(crate) const TAGS: &str = "the library's tags";
/// What a failure to read the objects while telling their kinds apart is about.
const OBJECTS: &str = "the library's objects";
/// The commit a library opened by `open_commit` reads, in its messages.
const COMMIT_OPENED: &str = "the commit opened";

impl ReleaseStore for GitLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let read = listing::read(&self.repository, Asked::Template(template))?;
        read.of(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        listing::read(&self.repository, Asked::Every)
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        match pin::commit_with_id(&self.repository, commit) {
            Ok(id) => Ok(Some(LibraryAtCommit {
                commit: id.to_string(),
                library: Box::new(LibraryAt::new(&self.repository, id, COMMIT_OPENED)),
            })),
            Err(PinProblem::NotAnId | PinProblem::Unknown) => Ok(None),
            Err(PinProblem::Ambiguous) => Err(OpenCommitError::Ambiguous {
                commit: commit.to_string(),
            }),
            Err(PinProblem::Unreadable(error)) => {
                Err(OpenCommitError::Store(failure(OBJECTS, error)))
            }
        }
    }
}

/// A release as its tag names it: the template and the version.
pub(crate) struct NamedRelease {
    pub template: String,
    pub version: Version,
}

/// The release a tag of this name (without `refs/tags/`) is, or `None` for a tag that is no
/// release: the one rule for the listing and for a release's write (`write/release/naming.rs`).
/// The name must be `<template>@<version>` as the core reads that text, so the last `@` alone
/// separates the version, and a name that only starts like a template is another template's.
/// A name git refuses as a tag releases nothing, whatever it reads as.
pub(crate) fn release_named(tag_name: &str) -> Option<NamedRelease> {
    if !Tag::is_valid_name(tag_name) {
        return None;
    }
    let release = TemplateReference::parse(tag_name).ok()?;
    let version = release.version()?.clone();
    Some(NamedRelease {
        template: release.name().to_string(),
        version,
    })
}
