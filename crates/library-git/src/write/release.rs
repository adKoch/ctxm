//! Storing a release (REQ-010 §2.2): one commit holding the template's released
//! `template.toml`, and on it the annotated tag `<template>@<version>` carrying the release
//! time; both or neither.
//!
//! Every refusal comes before anything is written: the branch, the identifier, the template, the
//! tag's name (`naming.rs`) and the user's uncommitted work. Then the objects are written, which
//! no reference names yet, the working tree and the index get the new text, and last the two
//! references move (`publish.rs`). A failure at any step leaves no new commit on the branch and
//! no new tag, and no tag is ever moved or replaced. Where taking a step back fails too, the
//! answer is `ReleaseError::Unfinished`, naming what is left.
//! The page: `wiki/pages/core/library/versions/port/writes.md`; the probes:
//! `wiki/pages/testing/library-probes/git-writer-probes/releases.md`.

mod naming;
mod publish;

use ctxm_core::library::{
    NewRelease, Release, ReleaseError, ReleaseTime, ReleaseWriter, Unfinished, WriteError,
};
use git2::{Commit, ObjectType, Oid, Repository, Signature};

use super::description::refuse_if_stale;
use super::manifest_change::ManifestChange;
use super::{failed, signature};
use crate::library::GitLibrary;
use crate::placement::Placement;
use publish::{Publication, Stopped};

impl ReleaseWriter for GitLibrary {
    /// Commits on the branch `HEAD` points to at the checks, only if its tip is still `read_at`,
    /// and tags that commit; the pin does not move. The release time is the tag's, from the
    /// system clock.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError> {
        let repository = &self.repository;
        let (branch, parent) = checked_out_branch(repository)?;
        refuse_if_stale(&parent, &release.read_at)?;
        let change = ManifestChange::new(repository, parent, release.template.as_str())?;
        let tag = naming::new_tag_name(repository, release)?;
        change.refuse_if_unsaved()?;
        let releasing = Releasing {
            repository,
            release,
            branch,
            tag,
            change,
        };
        releasing.run()
    }
}

/// The full name and the tip of the checked-out branch, read from one look at `HEAD`: the
/// release moves this branch, whatever `HEAD` names by the time the references move. A
/// detached `HEAD` is refused, as is a branch whose name is not UTF-8, before anything is
/// written.
fn checked_out_branch(repository: &Repository) -> Result<(String, Commit<'_>), WriteError> {
    let head = repository.head().map_err(failed)?;
    if !head.is_branch() {
        return Err(WriteError::DetachedHead);
    }
    let name = head
        .name()
        .ok_or_else(|| WriteError::Failed("the branch's name is not UTF-8".to_string()))?;
    Ok((name.to_string(), head.peel_to_commit().map_err(failed)?))
}

/// One release being stored: what the core planned, the branch it goes on, the tag's checked
/// name, and the template's `template.toml` as the branch's tip holds it.
struct Releasing<'a> {
    repository: &'a Repository,
    release: &'a NewRelease,
    branch: String,
    tag: String,
    change: ManifestChange<'a>,
}

impl Releasing<'_> {
    /// The objects, the working tree and the index, then the references.
    fn run(&self) -> Result<Release, ReleaseError> {
        let edited = self.change.edited(self.release.manifest.as_bytes())?;
        let tree = self.change.tree_with(&edited)?;
        let releaser = signature(self.repository)?;
        let commit = self.commit_object(tree, &releaser)?;
        let annotation = self.annotate(commit, &releaser)?;
        self.change
            .apply_to_worktree(&edited)
            .map_err(|error| self.taken_back(Stopped::before_the_tag(error), &edited))?;
        self.publish(commit, annotation)
            .map_err(|stopped| self.taken_back(stopped, &edited))?;
        Ok(Release {
            version: self.release.version.clone(),
            commit: commit.to_string(),
            released_at: ReleaseTime::from_unix_seconds(releaser.when().seconds()),
        })
    }

    /// The release's commit on top of the tip, on no branch yet.
    fn commit_object(&self, tree: Oid, releaser: &Signature<'_>) -> Result<Oid, WriteError> {
        let tree = self.repository.find_tree(tree).map_err(failed)?;
        let parents = [self.change.parent()];
        let message = self.message();
        let made = self
            .repository
            .commit(None, releaser, releaser, &message, &tree, &parents);
        made.map_err(failed)
    }

    /// The tag object on the commit, carrying the release time; no reference names it yet. Its
    /// message ends in a line break, as `git tag -a` writes one.
    fn annotate(&self, commit: Oid, releaser: &Signature<'_>) -> Result<Oid, WriteError> {
        let target = self
            .repository
            .find_object(commit, Some(ObjectType::Commit))
            .map_err(failed)?;
        let made = self.repository.tag_annotation_create(
            &self.tag,
            &target,
            releaser,
            &format!("{}\n", self.message()),
        );
        made.map_err(failed)
    }

    fn publish(&self, commit: Oid, annotation: Oid) -> Result<(), Stopped> {
        let message = self.message();
        let publication = Publication {
            release: self.release,
            branch: &self.branch,
            tag: &self.tag,
            message: &message,
            annotation,
            parent: self.change.parent().id(),
            commit,
        };
        publish::publish(self.repository, &publication)
    }

    /// The working tree and the index go back; the answer is the cause alone when nothing is
    /// left, and `Unfinished` naming the tag or the file when something is.
    fn taken_back(&self, stopped: Stopped, edited: &Placement<'_>) -> ReleaseError {
        let file_left = self.change.undo_worktree(edited).is_err();
        if !stopped.tag_left && !file_left {
            return *stopped.cause;
        }
        ReleaseError::Unfinished(Box::new(Unfinished {
            template: self.release.template.to_string(),
            version: self.release.version.clone(),
            cause: *stopped.cause,
            tag: stopped.tag_left.then(|| self.tag.clone()),
            file: file_left.then(|| self.change.path().to_string()),
        }))
    }

    /// The commit's and the tag's message: the release's name.
    fn message(&self) -> String {
        format!("Release {}", self.tag)
    }
}

#[cfg(test)]
mod tests;
