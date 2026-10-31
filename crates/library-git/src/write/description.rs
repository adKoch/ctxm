//! Changing a template's description as one commit on the checked-out branch (TSK-070).
//!
//! The commit is the tip's tree with only the template's `template.toml` changed, and that text
//! is the core's (`Manifest::replace_description`). The file is also written to the working tree
//! and the index, but only where both still hold the committed version: a change of the user
//! there is never overwritten.

use std::fs;
use std::path::{Path, PathBuf};

use ctxm_core::library::{Manifest, WriteError};
use git2::{Commit, Index, Oid, Repository};

use super::committed::{committed_template, read_without_symlinks, CommittedFile};
use super::{commit, failed, forget, fresh_index, NewCommit};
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
    parent: Commit<'a>,
    template: &'a str,
    committed: CommittedFile,
}

impl<'a> Describing<'a> {
    /// Finds the template's file in `parent`; a name that is no local template is refused.
    pub fn new(
        repository: &'a Repository,
        parent: Commit<'a>,
        template: &'a str,
    ) -> Result<Self, WriteError> {
        let committed = committed_template(repository, &parent, template)?;
        Ok(Self {
            repository,
            parent,
            template,
            committed,
        })
    }

    /// Checks, the new tree, the working-tree file, the index, the commit: the order of a copy.
    pub fn run(&self, description: &str) -> Result<Oid, WriteError> {
        let text = Manifest::replace_description(self.template, &self.committed.text, description)
            .map_err(WriteError::Template)?;
        if text == self.committed.text {
            return Ok(self.parent.id());
        }
        self.refuse_if_unsaved()?;
        let edited = self.placement(text.as_bytes())?;
        let tree = self.new_tree(&edited)?;
        self.write_file(edited.bytes)?;
        self.stage_and_commit(&edited, tree)
            .inspect_err(|_| self.restore_file())
    }

    /// The user's index entry and working-tree file must be the committed ones.
    fn refuse_if_unsaved(&self) -> Result<(), WriteError> {
        let Some(root) = self.repository.workdir() else {
            return Ok(());
        };
        let index = fresh_index(self.repository)?;
        let staged = index.get_path(Path::new(&self.committed.path), 0);
        let committed = self.committed_entry().index_entry();
        let staged_as_committed =
            staged.is_some_and(|entry| entry.id == committed.id && entry.mode == committed.mode);
        let on_disk = read_without_symlinks(root, &self.committed.path);
        if staged_as_committed && on_disk.as_deref() == Some(self.committed.text.as_bytes()) {
            return Ok(());
        }
        Err(WriteError::Unsaved(self.committed.path.clone()))
    }

    fn placement<'b>(&self, bytes: &'b [u8]) -> Result<Placement<'b>, WriteError> {
        Ok(Placement {
            path: self.committed.path.clone(),
            bytes,
            id: self.repository.blob(bytes).map_err(failed)?,
            executable: self.committed.executable,
        })
    }

    fn new_tree(&self, edited: &Placement<'_>) -> Result<Oid, WriteError> {
        let mut base = Index::new().map_err(failed)?;
        base.read_tree(&self.parent.tree().map_err(failed)?)
            .map_err(failed)?;
        base.add(&edited.index_entry()).map_err(failed)?;
        base.write_tree_to(self.repository).map_err(failed)
    }

    fn write_file(&self, bytes: &[u8]) -> Result<(), WriteError> {
        let Some(target) = self.target() else {
            return Ok(());
        };
        // Raw: `WriteError` escapes the reason when it is printed.
        fs::write(&target, bytes)
            .map_err(|error| WriteError::Failed(format!("`{}`: {error}", self.committed.path)))
    }

    /// Best effort: the commit failed, so the file goes back to its committed text.
    fn restore_file(&self) {
        if let Some(target) = self.target() {
            let _ = fs::write(target, &self.committed.text);
        }
    }

    /// Stages the new file, then commits; if the commit fails the committed entry is put back.
    fn stage_and_commit(&self, edited: &Placement<'_>, tree: Oid) -> Result<Oid, WriteError> {
        self.stage(edited)?;
        let message = format!("Change the description of template {}", self.template);
        let change = NewCommit {
            tree,
            message: &message,
        };
        commit(self.repository, &self.parent, &change).inspect_err(|_| self.unstage())
    }

    /// Best effort: the commit failed, so the index goes back to the committed entry.
    fn unstage(&self) {
        let _ = self.stage(&self.committed_entry());
    }

    fn stage(&self, file: &Placement<'_>) -> Result<(), WriteError> {
        if self.repository.is_bare() {
            return Ok(());
        }
        let mut index = fresh_index(self.repository)?;
        index.add(&file.index_entry()).map_err(failed)?;
        index
            .write()
            .map_err(failed)
            .inspect_err(|_| forget(&mut index))
    }

    fn committed_entry(&self) -> Placement<'_> {
        Placement {
            path: self.committed.path.clone(),
            bytes: self.committed.text.as_bytes(),
            id: self.committed.id,
            executable: self.committed.executable,
        }
    }

    /// The file in the working tree; `None` in a bare repository.
    fn target(&self) -> Option<PathBuf> {
        let root = self.repository.workdir()?;
        Some(root.join(&self.committed.path))
    }
}
