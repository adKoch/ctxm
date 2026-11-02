//! Storing an authored template (TSK-081's `AuthorPlan`) as one commit on the checked-out branch
//! (TSK-082, ADR-019 §2–3).
//!
//! The commit is the tip's tree with the template's `template.toml`, the plan's fragment writes
//! and its removals, nothing else. The working tree and the index follow, but only where both
//! still hold the tip's version (or nothing, for a new path): the user's uncommitted work is never
//! overwritten or removed. The order is a description save's: checks, tree, working tree, index,
//! commit; a failure after the working tree puts it and the index back.

mod changes;
mod tip;
mod worktree;

use std::path::Path;

use ctxm_core::library::{AuthorPlan, WriteError};
use git2::{Commit, Index, Oid, Repository};

use super::{commit, failed, forget, fresh_index, NewCommit};
use changes::Change;

/// One authored template being stored on top of the branch's tip `parent`.
pub(super) struct Authoring<'a> {
    repository: &'a Repository,
    parent: Commit<'a>,
    plan: &'a AuthorPlan,
    changes: Vec<Change<'a>>,
}

impl<'a> Authoring<'a> {
    /// Checks the plan against the tip; refuses a malformed plan, an edit of no local template
    /// and a new path the tip already uses.
    pub fn new(
        repository: &'a Repository,
        parent: Commit<'a>,
        plan: &'a AuthorPlan,
    ) -> Result<Self, WriteError> {
        let changes = changes::collect(repository, &parent, plan)?;
        Ok(Self {
            repository,
            parent,
            plan,
            changes,
        })
    }

    pub fn run(&self) -> Result<Oid, WriteError> {
        let Some(root) = self.repository.workdir() else {
            return self.commit(self.new_tree()?);
        };
        worktree::refuse_if_unsaved(root, &fresh_index(self.repository)?, &self.changes)?;
        let tree = self.new_tree()?;
        let written = worktree::write(root, &self.changes)?;
        self.stage_and_commit(tree).inspect_err(|_| written.undo())
    }

    fn new_tree(&self) -> Result<Oid, WriteError> {
        let mut base = Index::new().map_err(failed)?;
        base.read_tree(&self.parent.tree().map_err(failed)?)
            .map_err(failed)?;
        for change in &self.changes {
            self.enter(&mut base, change)?;
        }
        base.write_tree_to(self.repository).map_err(failed)
    }

    fn enter(&self, index: &mut Index, change: &Change<'_>) -> Result<(), WriteError> {
        match &change.after {
            Some(after) => {
                self.repository.blob(after.bytes).map_err(failed)?;
                index.add(&after.index_entry()).map_err(failed)
            }
            None => index.remove_path(Path::new(&change.path)).map_err(failed),
        }
    }

    /// Stages the changes, then commits; if the commit fails the tip's entries are put back.
    fn stage_and_commit(&self, tree: Oid) -> Result<Oid, WriteError> {
        self.stage(Stage::Plan)?;
        self.commit(tree).inspect_err(|_| {
            let _ = self.stage(Stage::Tip);
        })
    }

    /// A failed stage leaves no entry behind in the cached index either.
    fn stage(&self, stage: Stage) -> Result<(), WriteError> {
        let mut index = fresh_index(self.repository)?;
        let staged = self
            .enter_staged(&mut index, stage)
            .and_then(|()| index.write().map_err(failed));
        if staged.is_err() {
            forget(&mut index);
        }
        staged
    }

    fn enter_staged(&self, index: &mut Index, stage: Stage) -> Result<(), WriteError> {
        for change in &self.changes {
            let entry = match stage {
                Stage::Plan => change.after.as_ref().map(|after| after.index_entry()),
                Stage::Tip => change.committed_entry().map(|before| before.index_entry()),
            };
            match entry {
                Some(entry) => index.add(&entry),
                None => index.remove_path(Path::new(&change.path)),
            }
            .map_err(failed)?;
        }
        Ok(())
    }

    fn commit(&self, tree: Oid) -> Result<Oid, WriteError> {
        let change = NewCommit {
            tree,
            message: &self.plan.message,
        };
        commit(self.repository, &self.parent, &change)
    }
}

/// Which version of the touched paths goes into the index: the plan's, or the tip's again after
/// a failed commit.
#[derive(Clone, Copy)]
enum Stage {
    Plan,
    Tip,
}
