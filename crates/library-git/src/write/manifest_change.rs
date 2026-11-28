//! A new text for one template's `template.toml`, as a description save (TSK-070) and a release
//! (REQ-010) commit it: the file as the branch's tip holds it, the tree with the new text, and
//! the same text in the working tree and the index, written only where both still hold the
//! committed file, so a change of the user there is never overwritten.

use std::fs;
use std::path::{Path, PathBuf};

use ctxm_core::library::WriteError;
use git2::{Commit, Index, Oid, Repository};

use super::committed::{committed_template, holds_committed, read_without_symlinks, CommittedFile};
use super::{failed, forget, fresh_index};
use crate::placement::Placement;

/// The template's `template.toml` as the tip holds it, about to get a new text.
pub(super) struct ManifestChange<'a> {
    repository: &'a Repository,
    parent: Commit<'a>,
    committed: CommittedFile,
}

impl<'a> ManifestChange<'a> {
    /// Finds the template's file in `parent`; a name that is no local template is refused.
    pub fn new(
        repository: &'a Repository,
        parent: Commit<'a>,
        template: &str,
    ) -> Result<Self, WriteError> {
        let committed = committed_template(repository, &parent, template)?;
        Ok(Self {
            repository,
            parent,
            committed,
        })
    }

    /// The commit the change builds on: the branch's tip when the write began.
    pub fn parent(&self) -> &Commit<'a> {
        &self.parent
    }

    pub fn committed_text(&self) -> &str {
        &self.committed.text
    }

    /// The user's index entry and working-tree file must be the committed ones.
    pub fn refuse_if_unsaved(&self) -> Result<(), WriteError> {
        let Some(root) = self.repository.workdir() else {
            return Ok(());
        };
        let index = fresh_index(self.repository)?;
        if holds_committed(root, &index, &self.committed_entry()) {
            return Ok(());
        }
        Err(WriteError::Unsaved(self.committed.path.clone()))
    }

    /// The file with the new text, its blob written to the object database.
    pub fn edited<'b>(&self, bytes: &'b [u8]) -> Result<Placement<'b>, WriteError> {
        Ok(Placement {
            path: self.committed.path.clone(),
            bytes,
            id: self.repository.blob(bytes).map_err(failed)?,
            executable: self.committed.executable,
        })
    }

    /// The tip's tree with only the file replaced by `edited`.
    pub fn tree_with(&self, edited: &Placement<'_>) -> Result<Oid, WriteError> {
        let mut base = Index::new().map_err(failed)?;
        base.read_tree(&self.parent.tree().map_err(failed)?)
            .map_err(failed)?;
        base.add(&edited.index_entry()).map_err(failed)?;
        base.write_tree_to(self.repository).map_err(failed)
    }

    /// The path of the template's `template.toml` in the repository.
    pub fn path(&self) -> &str {
        &self.committed.path
    }

    /// Writes the new text to the working tree and stages it. A text equal to the committed one
    /// leaves both as they are. After a failure, here or in a later step, `undo_worktree` puts
    /// back what was changed.
    pub fn apply_to_worktree(&self, edited: &Placement<'_>) -> Result<(), WriteError> {
        if self.holds_already(edited) {
            return Ok(());
        }
        self.write_file(edited.bytes)?;
        self.stage(edited)
    }

    /// The index entry and the file go back to the committed version, each only where it still
    /// holds `edited`, so what the user staged or wrote since is kept, and a text equal to the
    /// committed one changes nothing. An error means the file or its entry may still hold
    /// `edited`.
    pub fn undo_worktree(&self, edited: &Placement<'_>) -> Result<(), WriteError> {
        if self.holds_already(edited) {
            return Ok(());
        }
        let unstaged = self.unstage(edited);
        let restored = self.restore_file(edited);
        unstaged.and(restored)
    }

    /// Whether `edited` is the committed text: the working tree and the index were checked to
    /// hold it (`refuse_if_unsaved`), so applying it and taking it back both touch neither. The
    /// one guard for both: without it an unchanged text is written and staged again, which
    /// fails where the index cannot be written and leaves a release unfinished over nothing.
    fn holds_already(&self, edited: &Placement<'_>) -> bool {
        edited.id == self.committed.id
    }

    fn write_file(&self, bytes: &[u8]) -> Result<(), WriteError> {
        let Some(target) = self.target() else {
            return Ok(());
        };
        // Raw: `WriteError` escapes the reason when it is printed.
        fs::write(&target, bytes)
            .map_err(|error| WriteError::Failed(format!("`{}`: {error}", self.committed.path)))
    }

    /// The file goes back to its committed text if it still holds `edited`.
    fn restore_file(&self, edited: &Placement<'_>) -> Result<(), WriteError> {
        let Some(root) = self.repository.workdir() else {
            return Ok(());
        };
        if read_without_symlinks(root, &edited.path).as_deref() != Some(edited.bytes) {
            return Ok(());
        }
        self.write_file(self.committed.text.as_bytes())
    }

    /// The entry goes back to the committed blob if it still records `edited`.
    fn unstage(&self, edited: &Placement<'_>) -> Result<(), WriteError> {
        if self.repository.is_bare() {
            return Ok(());
        }
        let index = fresh_index(self.repository)?;
        let staged = index.get_path(Path::new(&edited.path), 0);
        if staged.is_none_or(|entry| entry.id != edited.id) {
            return Ok(());
        }
        self.write_entry(index, &self.committed_entry())
    }

    fn stage(&self, file: &Placement<'_>) -> Result<(), WriteError> {
        if self.repository.is_bare() {
            return Ok(());
        }
        self.write_entry(fresh_index(self.repository)?, file)
    }

    fn write_entry(&self, mut index: Index, file: &Placement<'_>) -> Result<(), WriteError> {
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

#[cfg(test)]
mod tests;
