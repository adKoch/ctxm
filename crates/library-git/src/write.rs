//! Writing a copy into the library as one commit on the checked-out branch (TSK-022).
//!
//! The commit is built from `HEAD`'s tree plus the new files only. The new files are also written
//! to the working tree and entered in the index, so the branch, the index and the disk agree about
//! them; every other path, staged change or untracked file of the user is left as it is. A
//! description change (TSK-070) is the same kind of commit (`write/description.rs`), and so is an
//! authored template (TSK-082, `write/author.rs`).

mod author;
mod committed;
mod description;

use std::path::Path;

use ctxm_core::library::{AuthorPlan, CopyPlan, LibraryWriter, WriteError};
use git2::{Commit, Index, Oid, Repository, Signature};

use crate::identity::committer;
use crate::library::GitLibrary;
use crate::placement::{occupied_in, placements, Placement};
use crate::workdir::Workdir;

impl LibraryWriter for GitLibrary {
    /// Commits on the branch `HEAD` points to, which may be ahead of the pinned commit; the pin
    /// does not move. Refuses, with nothing changed, when any new path is already used in `HEAD`'s
    /// tree, in the index or on disk.
    fn store_copy(&self, plan: &CopyPlan) -> Result<String, WriteError> {
        let repository = &self.repository;
        let copying = Copying {
            repository,
            plan,
            files: placements(plan)?,
            parent: head_commit(repository)?,
        };
        copying.run().map(|id| id.to_string())
    }

    /// Commits on the branch `HEAD` points to, only if its tip is still `read_at`. Refuses, with
    /// nothing changed, a name that is no local template and a `template.toml` with changes of
    /// the user in the index or the working tree. An unchanged description writes nothing and
    /// returns the tip.
    fn store_description(
        &self,
        template: &str,
        read_at: &str,
        description: &str,
    ) -> Result<String, WriteError> {
        let parent = head_commit(&self.repository)?;
        description::refuse_if_stale(&parent, read_at)?;
        let describing = description::Describing::new(&self.repository, parent, template)?;
        describing.run(description).map(|id| id.to_string())
    }

    /// As a description save: only at `read_at`, never over uncommitted work (`write/author.rs`).
    fn store_template(&self, plan: &AuthorPlan, read_at: &str) -> Result<String, WriteError> {
        let parent = head_commit(&self.repository)?;
        description::refuse_if_stale(&parent, read_at)?;
        if plan.changes_nothing() {
            return Ok(parent.id().to_string());
        }
        let authoring = author::Authoring::new(&self.repository, parent, plan)?;
        authoring.run().map(|id| id.to_string())
    }
}

/// One copy being stored: the plan, its files at their repository paths, and the commit it
/// builds on.
struct Copying<'a> {
    repository: &'a Repository,
    plan: &'a CopyPlan,
    files: Vec<Placement<'a>>,
    parent: Commit<'a>,
}

impl Copying<'_> {
    fn run(&self) -> Result<Oid, WriteError> {
        let tree = self.new_tree()?;
        let workdir = Workdir::new(self.repository.workdir());
        workdir.ensure_free(&self.files)?;
        let placed = workdir.place(&self.files)?;
        self.stage_and_commit(tree).inspect_err(|_| placed.undo())
    }

    /// The tree of the new commit; fails if a new path is taken in `HEAD` or in the index.
    fn new_tree(&self) -> Result<Oid, WriteError> {
        let mut base = Index::new().map_err(failed)?;
        base.read_tree(&self.parent.tree().map_err(failed)?)
            .map_err(failed)?;
        self.refuse_if_occupied(&base)?;
        if !self.repository.is_bare() {
            self.refuse_if_occupied(&fresh_index(self.repository)?)?;
        }
        for file in &self.files {
            self.repository.blob(file.bytes).map_err(failed)?;
            base.add(&file.index_entry()).map_err(failed)?;
        }
        base.write_tree_to(self.repository).map_err(failed)
    }

    fn refuse_if_occupied(&self, index: &Index) -> Result<(), WriteError> {
        match occupied_in(index, &self.files) {
            Some(path) => Err(WriteError::Occupied(path)),
            None => Ok(()),
        }
    }

    /// Enters the files in the index, then commits; if the commit fails the index is put back.
    fn stage_and_commit(&self, tree: Oid) -> Result<Oid, WriteError> {
        self.stage()?;
        let change = NewCommit {
            tree,
            message: &self.plan.message,
        };
        commit(self.repository, &self.parent, &change).inspect_err(|_| self.unstage())
    }

    fn stage(&self) -> Result<(), WriteError> {
        if self.repository.is_bare() {
            return Ok(());
        }
        let mut index = fresh_index(self.repository)?;
        for file in &self.files {
            index.add(&file.index_entry()).map_err(failed)?;
        }
        index
            .write()
            .map_err(failed)
            .inspect_err(|_| forget(&mut index))
    }

    /// Best effort: the commit failed, so the entries it would have matched must not stay staged.
    fn unstage(&self) {
        let Ok(mut index) = fresh_index(self.repository) else {
            return;
        };
        for file in &self.files {
            let _ = index.remove_path(Path::new(&file.path));
        }
        let _ = index.write();
    }
}

/// Drops unsaved changes of the cached index, so a failed write leaves no entries behind.
fn forget(index: &mut Index) {
    let _ = index.read(true);
}

/// The tip of the checked-out branch. A detached `HEAD` is refused: a commit made there would
/// belong to no branch and be easy to lose.
fn head_commit(repository: &Repository) -> Result<Commit<'_>, WriteError> {
    if repository.head_detached().map_err(failed)? {
        return Err(WriteError::DetachedHead);
    }
    let head = repository.head().map_err(failed)?;
    head.peel_to_commit().map_err(failed)
}

fn signature(repository: &Repository) -> Result<Signature<'static>, WriteError> {
    committer(repository).map_err(failed)
}

fn failed(error: git2::Error) -> WriteError {
    WriteError::Failed(error.message().to_string())
}

/// The index as it is on disk now. `Repository::index` hands out one cached copy that is never
/// reloaded, so a change staged by another process or handle would be lost on write.
fn fresh_index(repository: &Repository) -> Result<Index, WriteError> {
    let mut index = repository.index().map_err(failed)?;
    index.read(true).map_err(failed)?;
    Ok(index)
}

/// What a write commits: its tree and its message.
struct NewCommit<'a> {
    tree: Oid,
    message: &'a str,
}

/// Commits `change` on top of `parent`, the branch's tip when the write began. libgit2 refuses to
/// move `HEAD` unless the parent is still its tip, so a concurrent commit makes this fail rather
/// than being overwritten.
fn commit(
    repository: &Repository,
    parent: &Commit<'_>,
    change: &NewCommit<'_>,
) -> Result<Oid, WriteError> {
    let tree = repository.find_tree(change.tree).map_err(failed)?;
    let author = signature(repository)?;
    repository
        .commit(
            Some("HEAD"),
            &author,
            &author,
            change.message,
            &tree,
            &[parent],
        )
        .map_err(failed)
}
