//! Storing a copy (TSK-022): the plan's files added to `HEAD`'s tree, written to the working tree
//! and the index, and committed; nothing already there is replaced.

use std::path::Path;

use ctxm_core::library::{CopyPlan, WriteError};
use git2::{Commit, Index, Oid, Repository};

use super::{commit, failed, forget, fresh_index, head_commit, NewCommit};
use crate::placement::{occupied_in, placements, Placement};
use crate::workdir::Workdir;

/// Commits the copy on the checked-out branch; refuses, with nothing changed, a path already
/// used in `HEAD`'s tree, in the index or on disk.
pub(super) fn store(repository: &Repository, plan: &CopyPlan) -> Result<Oid, WriteError> {
    let copying = Copying {
        repository,
        plan,
        files: placements(plan)?,
        parent: head_commit(repository)?,
    };
    copying.run()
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
