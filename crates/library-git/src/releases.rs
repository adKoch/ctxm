//! The read side of the versions port (REQ-010) over git tags: `ReleaseStore` on `GitLibrary`,
//! so an entry point passes its one adapter as the library and as its releases.
//!
//! A release is the tag `<template>@<version>`. Tag names and what they point to are input from
//! outside: any git user of the library can make, move or forge one. So a name is read only by
//! the core's grammar (`TemplateReference::parse`), a tag that is no release is left out and
//! never repaired, and a release that marks no commit is an error (`tag.rs`). The tags are the
//! repository's, whatever commit the library is pinned to.
//! The page: `wiki/pages/core/library/versions/port/README.md`.

mod tag;

use ctxm_core::library::{
    LibraryAtCommit, Release, ReleaseStore, ReleaseTime, StoreError, TemplateReference, Version,
};
use git2::{Oid, Reference, Repository};

use crate::at_commit::LibraryAt;
use crate::error::quoted;
use crate::library::GitLibrary;
use crate::pin::{self, PinProblem};
use crate::tree::failure;

/// Every tag at any depth, so the release of a nested template (`group/inner@1.0`) is among
/// them. Listed as references: libgit2's lists of tag names lose every tag beside one name it
/// refuses, without an error.
const EVERY_TAG: &str = "refs/tags/*";
const TAG_PREFIX: &str = "refs/tags/";
/// What a failure to list the tags is about, where `failure` names a path.
const TAGS: &str = "the library's tags";

impl ReleaseStore for GitLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let tags = self.repository.references_glob(EVERY_TAG);
        let mut releases = Vec::new();
        for tag in tags.map_err(|error| failure(TAGS, error))? {
            let tag = tag.map_err(|error| failure(TAGS, error))?;
            releases.extend(release_of(&self.repository, &tag, template)?);
        }
        Ok(releases)
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, StoreError> {
        match pin::commit_with_id(&self.repository, commit) {
            Ok(id) => Ok(Some(self.at_commit(id))),
            Err(PinProblem::NotAnId | PinProblem::Unknown) => Ok(None),
            Err(PinProblem::Ambiguous) => Err(ambiguous(commit)),
        }
    }
}

impl GitLibrary {
    fn at_commit(&self, commit: Oid) -> LibraryAtCommit<'_> {
        LibraryAtCommit {
            commit: commit.to_string(),
            library: Box::new(LibraryAt::new(&self.repository, commit)),
        }
    }
}

/// The release of `template` the tag is, with the commit it marks now, or `None` for a tag that
/// is no release of it. A tag whose name is not UTF-8 is none: no template has such a name.
fn release_of(
    repository: &Repository,
    tag: &Reference<'_>,
    template: &str,
) -> Result<Option<Release>, StoreError> {
    let named = tag.name().and_then(|name| version_released(name, template));
    let Some(version) = named else {
        return Ok(None);
    };
    let read = tag::read(repository, tag);
    let marked = read.map_err(|problem| unreadable(template, &version, &problem))?;
    Ok(Some(Release {
        version,
        commit: marked.commit.to_string(),
        released_at: ReleaseTime::from_unix_seconds(marked.released_at),
    }))
}

/// The version of `template` that the tag with this full reference name releases, or `None`:
/// the name must be `<template>@<version>` as the core reads that text, so the last `@` alone
/// separates the version, and a name that only starts like the template is another template's.
fn version_released(reference_name: &str, template: &str) -> Option<Version> {
    let tag_name = reference_name.strip_prefix(TAG_PREFIX)?;
    let release = TemplateReference::parse(tag_name).ok()?;
    if release.name() != template {
        return None;
    }
    release.version().cloned()
}

/// The template and the version passed the core's checks; they are quoted all the same, like
/// every name in a message.
fn unreadable(template: &str, version: &Version, problem: &tag::Unreadable) -> StoreError {
    StoreError(format!(
        "the release {} marks no commit: its tag {problem}; put the tag back on the commit it \
         released, or delete it",
        quoted(&format!("{template}@{version}"))
    ))
}

fn ambiguous(commit: &str) -> StoreError {
    StoreError(format!(
        "the commit id {} is ambiguous in the library; use more digits",
        quoted(commit)
    ))
}
