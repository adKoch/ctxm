//! What a transaction did, so that it can be taken back (ADR-004).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ctxm_core::history::ProjectError;

/// Moves a file; a field of the adapter so that tests can make a step fail.
pub(crate) type Rename = Box<dyn Fn(&Path, &Path) -> io::Result<()>>;

/// The real rename.
pub(crate) fn rename_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// One finished step. `path` is the project path, for error messages.
pub(crate) enum Undo {
    /// A new file was placed: remove it.
    Delete { path: String, target: PathBuf },
    /// A file was replaced or removed: its old content waits in `backup`.
    Restore {
        path: String,
        target: PathBuf,
        backup: PathBuf,
    },
    /// A folder was made: remove it again.
    RemoveFolder { folder: PathBuf },
}

/// Takes every step back, newest first, and does not stop at a failure. The error is the cause,
/// or `RollbackFailed` for the first file that could not be restored.
pub(crate) fn roll_back(steps: &[Undo], rename: &Rename, cause: ProjectError) -> ProjectError {
    let failures: Vec<ProjectError> = steps
        .iter()
        .rev()
        .filter_map(|step| step.revert(rename).err())
        .collect();
    failures.into_iter().next().unwrap_or(cause)
}

/// The change is final: the saved old content is no longer needed.
pub(crate) fn discard_backups(steps: &[Undo]) {
    for step in steps {
        if let Undo::Restore { backup, .. } = step {
            let _ = fs::remove_file(backup);
        }
    }
}

impl Undo {
    fn revert(&self, rename: &Rename) -> Result<(), ProjectError> {
        match self {
            Self::Delete { path, target } => delete_placed(target).map_err(|e| lost(path, &e)),
            Self::Restore {
                path,
                target,
                backup,
            } => restore(rename, backup, target).map_err(|e| lost(path, &e)),
            // A folder that gained other content in the meantime stays.
            Self::RemoveFolder { folder } => {
                let _ = fs::remove_dir(folder);
                Ok(())
            }
        }
    }
}

/// Puts the old content back. When the target is still the backup's hard link, the rename does
/// nothing and leaves both names, so the backup is removed afterwards in any case.
fn restore(rename: &Rename, backup: &Path, target: &Path) -> io::Result<()> {
    rename(backup, target)?;
    let _ = fs::remove_file(backup);
    Ok(())
}

/// Removes a file this transaction placed. Whatever else sits there (a link, a folder) is not
/// ours and stays: a rollback never removes a symlink.
fn delete_placed(target: &Path) -> io::Result<()> {
    match fs::symlink_metadata(target) {
        Ok(found) if found.is_file() => fs::remove_file(target),
        _ => Ok(()),
    }
}

fn lost(path: &str, error: &io::Error) -> ProjectError {
    ProjectError::RollbackFailed {
        path: path.to_string(),
        message: error.to_string(),
    }
}
