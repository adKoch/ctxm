//! Applies a plan one change at a time, remembering how to take each step back (ADR-004).
//! A file is never edited in place: the new content is staged next to the target and renamed
//! over it, and the old content waits in a backup until the whole plan has succeeded.

use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use ctxm_core::history::{FileAction, FileChange, ProjectError, WritePlan};

use crate::error::failed;
use crate::folders::{make_missing, remove_emptied, remove_if_empty};
use crate::identity::FileId;
use crate::mode::ExecuteBit;
use crate::stage::{sibling, stage, Content};
use crate::undo::{discard_backups, roll_back, Rename, Undo};

pub(crate) struct Transaction<'a> {
    root: &'a Path,
    rename: &'a Rename,
    steps: Vec<Undo>,
    /// Files this transaction put in place, to notice a second name for one of them.
    placed: HashSet<FileId>,
    removed: Vec<&'a str>,
    serial: usize,
}

impl<'a> Transaction<'a> {
    pub fn new(root: &'a Path, rename: &'a Rename) -> Self {
        Self {
            root,
            rename,
            steps: Vec::new(),
            placed: HashSet::new(),
            removed: Vec::new(),
            serial: 0,
        }
    }

    /// Applies every change, or takes back what was done and returns why it stopped.
    pub fn run(mut self, plan: &'a WritePlan) -> Result<(), ProjectError> {
        match self.apply_all(plan) {
            Ok(()) => {
                self.finish(plan);
                Ok(())
            }
            Err(cause) => Err(roll_back(&self.steps, self.rename, cause)),
        }
    }

    fn apply_all(&mut self, plan: &'a WritePlan) -> Result<(), ProjectError> {
        plan.changes()
            .iter()
            .try_for_each(|change| self.apply(change))
    }

    fn apply(&mut self, change: &'a FileChange) -> Result<(), ProjectError> {
        let path = change.path.as_str();
        match &change.action {
            FileAction::Write { bytes, executable } => self.write(
                path,
                &Content {
                    bytes,
                    execute: ExecuteBit::of(change, *executable),
                },
            ),
            FileAction::Remove => self.remove(path),
        }
    }

    /// Backups first: they sit beside their files, in the folders then removed when empty.
    fn finish(self, plan: &WritePlan) {
        discard_backups(&self.steps);
        for path in &self.removed {
            remove_emptied(self.root, path);
        }
        plan.empty_folders()
            .iter()
            .for_each(|folder| remove_if_empty(self.root, folder));
    }

    fn write(&mut self, path: &str, content: &Content<'_>) -> Result<(), ProjectError> {
        let target = self.root.join(path);
        let existing = self.existing(path, &target)?;
        make_missing(self.root, path, &mut self.steps)?;
        let staged = self.next_sibling(&target, "tmp");
        let id = stage(&staged, content, existing.as_ref()).map_err(|e| failed(path, &e))?;
        self.note_placed(id);
        if existing.is_some() {
            self.back_up_or_discard(path, &target, &staged)?;
        }
        let placed = self.move_into_place(path, &staged, &target);
        if placed.is_err() && existing.is_some() {
            self.drop_unneeded_backup(&target);
        }
        placed?;
        if existing.is_none() {
            self.steps.push(Undo::Delete {
                path: path.to_string(),
                target,
            });
        }
        Ok(())
    }

    fn remove(&mut self, path: &'a str) -> Result<(), ProjectError> {
        let target = self.root.join(path);
        if self.existing(path, &target)?.is_none() {
            return Ok(());
        }
        self.back_up(path, &target)?;
        match fs::remove_file(&target) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                self.drop_unneeded_backup(&target);
                return Err(failed(path, &error));
            }
            _ => self.removed.push(path),
        }
        Ok(())
    }

    /// The file at `target` now, if any. A link is refused again here, and so is a file that
    /// is one this transaction placed under another name.
    fn existing(&self, path: &str, target: &Path) -> Result<Option<Metadata>, ProjectError> {
        let metadata = match fs::symlink_metadata(target) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(failed(path, &error)),
        };
        if metadata.file_type().is_symlink() {
            return Err(ProjectError::ThroughSymlink(path.to_string()));
        }
        match FileId::of(&metadata) {
            Some(id) if self.placed.contains(&id) => {
                Err(ProjectError::DuplicatePath(path.to_string()))
            }
            _ => Ok(Some(metadata)),
        }
    }

    fn note_placed(&mut self, id: Option<FileId>) {
        self.placed.extend(id);
    }

    /// Keeps the old content: a hard link leaves the target in place until the rename, and where
    /// the file system has none, the file moves aside instead.
    fn back_up(&mut self, path: &str, target: &Path) -> Result<(), ProjectError> {
        let backup = self.next_sibling(target, "bak");
        match fs::hard_link(target, &backup) {
            Ok(()) => {}
            // A stray file at the backup name must never be replaced by the fallback rename.
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                return Err(failed(path, &error))
            }
            Err(_) => (self.rename)(target, &backup).map_err(|error| failed(path, &error))?,
        }
        self.steps.push(Undo::Restore {
            path: path.to_string(),
            target: target.to_path_buf(),
            backup,
        });
        Ok(())
    }

    /// Without a backup the staged file is never used, and no temporary file may survive.
    fn back_up_or_discard(
        &mut self,
        path: &str,
        target: &Path,
        staged: &Path,
    ) -> Result<(), ProjectError> {
        self.back_up(path, target).inspect_err(|_| {
            let _ = fs::remove_file(staged);
        })
    }

    /// The rename into place or the removal failed. If the target is still the original (the
    /// backup is its hard link), nothing changed, so there is nothing to restore and a failed
    /// rollback must not name this file; a target that moved aside keeps its step.
    fn drop_unneeded_backup(&mut self, target: &Path) {
        if fs::symlink_metadata(target).is_err() {
            return;
        }
        if let Some(Undo::Restore { backup, .. }) = self.steps.pop() {
            let _ = fs::remove_file(backup);
        }
    }

    fn move_into_place(
        &self,
        path: &str,
        staged: &Path,
        target: &Path,
    ) -> Result<(), ProjectError> {
        (self.rename)(staged, target).map_err(|error| {
            let _ = fs::remove_file(staged);
            failed(path, &error)
        })
    }

    fn next_sibling(&mut self, target: &Path, purpose: &str) -> PathBuf {
        self.serial += 1;
        sibling(target, purpose, self.serial)
    }
}

/// The real rename.
pub(crate) fn rename_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}
