//! A plan of file changes that the port writes all or nothing (ADR-004).

use super::collision::{find_collision, Collision};
use super::port::ProjectError;
use crate::library::check_relative;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAction {
    /// Create the file or replace its bytes; `executable` sets its executable bit, and `false`
    /// keeps an existing one unless the change `clears_executable`.
    Write { bytes: Vec<u8>, executable: bool },
    /// Remove the file; one that is already gone is not an error. Folders it empties inside
    /// `.ctxm/` are removed too; folders of the project itself stay as they are.
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub action: FileAction,
    /// Only for a plain `Write`: an existing executable bit is cleared (`restore_plain`).
    clears_executable: bool,
}

impl FileChange {
    /// A write that sets the executable bit when `executable` and never clears one: a local
    /// `chmod +x` is a local edit.
    pub fn write(path: &str, bytes: Vec<u8>, executable: bool) -> Self {
        let action = FileAction::Write { bytes, executable };
        Self::new(path, action, false)
    }

    /// The one write that clears an executable bit: an unapply giving back an original that was
    /// not executable (ADR-016).
    pub fn restore_plain(path: &str, bytes: Vec<u8>) -> Self {
        let executable = false;
        let action = FileAction::Write { bytes, executable };
        Self::new(path, action, true)
    }

    pub fn remove(path: &str) -> Self {
        Self::new(path, FileAction::Remove, false)
    }

    /// Whether the write leaves the file without any executable bit, whatever it had.
    pub fn clears_executable(&self) -> bool {
        self.clears_executable
    }

    fn new(path: &str, action: FileAction, clears_executable: bool) -> Self {
        Self {
            path: path.to_string(),
            action,
            clears_executable,
        }
    }
}

/// Changes whose paths are canonical, name distinct files (case ignored) and do not need one
/// path to be both a file and a folder, so an adapter has nothing left to decide about the
/// shape of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritePlan {
    changes: Vec<FileChange>,
}

impl WritePlan {
    pub fn new(changes: Vec<FileChange>) -> Result<Self, ProjectError> {
        check_paths(&changes)?;
        check_no_collision(&changes)?;
        Ok(Self { changes })
    }

    pub fn changes(&self) -> &[FileChange] {
        &self.changes
    }
}

fn check_paths(changes: &[FileChange]) -> Result<(), ProjectError> {
    for change in changes {
        check_relative(&change.path).map_err(|problem| ProjectError::UnsafePath {
            path: change.path.clone(),
            problem,
        })?;
    }
    Ok(())
}

fn check_no_collision(changes: &[FileChange]) -> Result<(), ProjectError> {
    let paths = changes.iter().map(|change| change.path.as_str());
    match find_collision(paths) {
        None => Ok(()),
        Some(Collision::SameFile(path)) => Err(ProjectError::DuplicatePath(path)),
        Some(Collision::FileIsFolder(path)) => Err(ProjectError::Overlap(path)),
    }
}
