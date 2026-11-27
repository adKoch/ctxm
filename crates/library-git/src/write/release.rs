//! Storing a release (REQ-010 §2.2): one commit holding the template's released
//! `template.toml`, and on it the annotated tag `<template>@<version>` carrying the release
//! time; both or neither.
//!
//! Every refusal comes before anything is written: the branch, the identifier, the template, the
//! tag's name (`naming.rs`) and the user's uncommitted work. Then the objects are written, which
//! no reference names yet, the working tree and the index get the new text, and last the two
//! references move (`publish.rs`). A failure at any step leaves no new commit on the branch and
//! no new tag, and no tag is ever moved or replaced.
//! The page: `wiki/pages/core/library/versions/port/writes.md`; the probes:
//! `wiki/pages/testing/library-probes/git-writer-probes/releases.md`.

mod naming;
mod publish;

use ctxm_core::library::{
    NewRelease, Release, ReleaseError, ReleaseTime, ReleaseWriter, WriteError,
};
use git2::{ObjectType, Oid, Repository, Signature};

use super::description::refuse_if_stale;
use super::manifest_change::ManifestChange;
use super::{failed, head_commit, signature};
use crate::library::GitLibrary;
use publish::Publication;

impl ReleaseWriter for GitLibrary {
    /// Commits on the branch `HEAD` points to, only if its tip is still `read_at`, and tags that
    /// commit; the pin does not move. The release time is the tag's, from the system clock.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError> {
        let repository = &self.repository;
        let parent = head_commit(repository)?;
        refuse_if_stale(&parent, &release.read_at)?;
        let change = ManifestChange::new(repository, parent, release.template.as_str())?;
        let tag = naming::new_tag_name(repository, release)?;
        change.refuse_if_unsaved()?;
        let releasing = Releasing {
            repository,
            release,
            tag,
            change,
        };
        releasing.run()
    }
}

/// One release being stored: what the core planned, the tag's checked name, and the template's
/// `template.toml` as the branch's tip holds it.
struct Releasing<'a> {
    repository: &'a Repository,
    release: &'a NewRelease,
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
        self.change.apply_to_worktree(&edited)?;
        self.publish(commit, annotation)
            .inspect_err(|_| self.change.undo_worktree())?;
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

    fn publish(&self, commit: Oid, annotation: Oid) -> Result<(), ReleaseError> {
        let message = self.message();
        let publication = Publication {
            release: self.release,
            tag: &self.tag,
            message: &message,
            annotation,
            parent: self.change.parent().id(),
            commit,
        };
        publish::publish(self.repository, &publication)
    }

    /// The commit's and the tag's message: the release's name.
    fn message(&self) -> String {
        format!("Release {}", self.tag)
    }
}
