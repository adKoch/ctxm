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
//! The page: `wiki/pages/core/library/versions/port/git-adapter.md`.

mod loose;
mod tag;

pub(crate) use loose::tag_files;

use ctxm_core::library::{
    LibraryAtCommit, OpenCommitError, Release, ReleaseStore, ReleaseTime, StoreError,
    TemplateReference, Version,
};
use git2::{Reference, Repository, Tag};

use crate::error::quoted;
use crate::library::GitLibrary;
use crate::library_at::LibraryAt;
use crate::pin;
use crate::tree::failure;

/// Every tag at any depth, so the release of a nested template (`group/inner@1.0`) is among
/// them. Listed as references: libgit2's lists of tag names lose every tag beside one name it
/// refuses, without an error.
const EVERY_TAG: &str = "refs/tags/*";
const TAG_PREFIX: &str = "refs/tags/";
/// What a failure to list the tags is about, in place of a path.
pub(crate) const TAGS: &str = "the library's tags";
/// The commit a library opened by `open_commit` reads, in its messages.
const COMMIT_OPENED: &str = "the commit opened";

impl ReleaseStore for GitLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        refuse_damaged_files(&self.repository, template)?;
        let mut releases = Vec::new();
        for tag in self
            .repository
            .references_glob(EVERY_TAG)
            .map_err(tags_failure)?
        {
            let tag = tag.map_err(tags_failure)?;
            releases.extend(release_of(&self.repository, &tag, template)?);
        }
        Ok(releases)
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        let found = pin::commit_with_id(&self.repository, commit)?;
        Ok(found.map(|id| LibraryAtCommit {
            commit: id.to_string(),
            library: Box::new(LibraryAt::new(&self.repository, id, COMMIT_OPENED)),
        }))
    }
}

/// A release of `template` whose tag file git cannot read is an error: the listing would skip
/// the file and show nothing, or an older packed copy of the tag, in its place.
fn refuse_damaged_files(repository: &Repository, template: &str) -> Result<(), StoreError> {
    let files = loose::tag_files(repository)
        .map_err(|error| StoreError(format!("{}: {error}", quoted(TAGS))))?;
    for name in files {
        let Some(version) = version_released(&name, template) else {
            continue;
        };
        if let Some(problem) = loose::damage(repository, &name) {
            return Err(unreadable(template, &version, problem));
        }
    }
    Ok(())
}

fn tags_failure(error: git2::Error) -> StoreError {
    failure(TAGS, error)
}

/// The release of `template` the tag is, with the commit it marks now, or `None` for a tag that
/// is no release of it. A tag whose name is not UTF-8 is none: no template has such a name.
fn release_of(
    repository: &Repository,
    tag: &Reference<'_>,
    template: &str,
) -> Result<Option<Release>, StoreError> {
    let Some(version) = tag.name().and_then(|name| version_released(name, template)) else {
        return Ok(None);
    };
    let marked =
        tag::read(repository, tag).map_err(|problem| unreadable(template, &version, problem))?;
    Ok(Some(Release {
        version,
        commit: marked.commit.to_string(),
        released_at: ReleaseTime::from_unix_seconds(marked.released_at),
    }))
}

/// The version of `template` that the tag with this full reference name releases, or `None`.
fn version_released(reference_name: &str, template: &str) -> Option<Version> {
    let (name, version) = release_named(reference_name.strip_prefix(TAG_PREFIX)?)?;
    (name == template).then_some(version)
}

/// The release a tag of this name (without `refs/tags/`) is, or `None` for a tag that is no
/// release: the one rule for the listing and for a release's write (`write/release/naming.rs`).
/// The name must be `<template>@<version>` as the core reads that text, so the last `@` alone
/// separates the version, and a name that only starts like a template is another template's.
/// A name git refuses as a tag releases nothing, whatever it reads as.
pub(crate) fn release_named(tag_name: &str) -> Option<(String, Version)> {
    if !Tag::is_valid_name(tag_name) {
        return None;
    }
    let release = TemplateReference::parse(tag_name).ok()?;
    let version = release.version()?.clone();
    Some((release.name().to_string(), version))
}

/// The template and the version passed the core's checks; they are quoted all the same, like
/// every name in a message. Git's own failure gets no advice about the tag: the fault may lie
/// elsewhere in the repository.
fn unreadable(template: &str, version: &Version, problem: tag::Unreadable) -> StoreError {
    let release = quoted(&format!("{template}@{version}"));
    StoreError(match problem {
        tag::Unreadable::Failed(_) => format!("the release {release} {problem}"),
        problem => format!(
            "the release {release} marks no commit: its tag {problem}; put the tag back on the \
             commit it released, or delete it"
        ),
    })
}
