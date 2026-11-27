//! Changing a template's description as one commit on the checked-out branch (TSK-070).
//!
//! The commit is the tip's tree with only the template's `template.toml` changed, and that text
//! is the core's (`Manifest::replace_description`). The file is also written to the working tree
//! and the index, but only where both still hold the committed version (`manifest_change.rs`).

use ctxm_core::library::{Manifest, WriteError};
use git2::{Commit, Oid, Repository};

use super::manifest_change::ManifestChange;
use super::{commit, NewCommit};
use crate::placement::Placement;

/// Refuses when the branch's tip is not the commit the description was read at (a full id).
pub(super) fn refuse_if_stale(tip: &Commit<'_>, read_at: &str) -> Result<(), WriteError> {
    let current = tip.id().to_string();
    if read_at == current {
        return Ok(());
    }
    Err(WriteError::Stale {
        read_at: read_at.to_string(),
        current,
    })
}

/// One description change: the template's `template.toml` as the tip holds it.
pub(super) struct Describing<'a> {
    repository: &'a Repository,
    template: &'a str,
    change: ManifestChange<'a>,
}

impl<'a> Describing<'a> {
    /// Finds the template's file in `parent`; a name that is no local template is refused.
    pub fn new(
        repository: &'a Repository,
        parent: Commit<'a>,
        template: &'a str,
    ) -> Result<Self, WriteError> {
        let change = ManifestChange::new(repository, parent, template)?;
        Ok(Self {
            repository,
            template,
            change,
        })
    }

    /// Checks, the new tree, the working-tree file, the index, the commit: the order of a copy.
    pub fn run(&self, description: &str) -> Result<Oid, WriteError> {
        let committed = self.change.committed_text();
        let text = Manifest::replace_description(self.template, committed, description)
            .map_err(WriteError::Template)?;
        if text == committed {
            return Ok(self.change.parent().id());
        }
        self.change.refuse_if_unsaved()?;
        let edited = self.change.edited(text.as_bytes())?;
        let tree = self.change.tree_with(&edited)?;
        self.change
            .apply_to_worktree(&edited)
            .and_then(|()| self.commit(tree))
            .inspect_err(|_| self.take_back(&edited))
    }

    /// Best effort: a description save has no answer that names what a failed undo leaves (the
    /// release has, `ReleaseError::Unfinished`).
    fn take_back(&self, edited: &Placement<'_>) {
        let _ = self.change.undo_worktree(edited);
    }

    fn commit(&self, tree: Oid) -> Result<Oid, WriteError> {
        let message = format!("Change the description of template {}", self.template);
        let change = NewCommit {
            tree,
            message: &message,
        };
        commit(self.repository, self.change.parent(), &change)
    }
}
