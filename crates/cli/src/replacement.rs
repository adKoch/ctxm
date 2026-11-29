//! A file replaced all or nothing (`.claude/rules/cli.md` 10): the new text goes to a new file
//! beside it, on the disk before it is renamed into place, so an interrupted or failed write
//! leaves the old file whole. The registry and the config file are written this way.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Why a replacement failed; in either case the file is as it was.
#[derive(Debug)]
pub enum ReplaceError {
    /// Something was already at the staged path (a left-over, or a planted file, link or
    /// folder); it was left as it was. A later run stages under another name.
    StagedPathTaken(PathBuf),
    /// Creating, writing or renaming the staged file failed; a staged file this run created is
    /// removed.
    Failed(std::io::Error),
}

/// Replaces `path` with `text`; the new file gets `permissions` when given. On a failure `path`
/// is as it was, and the staged file is removed only when this run created it.
pub fn replace(
    path: &Path,
    text: &str,
    permissions: Option<&Permissions>,
) -> Result<(), ReplaceError> {
    let staged = staged_path(path);
    let file = create_staged(&staged)?;
    let replaced = fill(file, text, permissions).and_then(|()| fs::rename(&staged, path));
    if replaced.is_err() {
        let _ = fs::remove_file(&staged);
    }
    replaced.map_err(ReplaceError::Failed)
}

/// Unique per process, so two `ctxm` runs never write the same staged file.
fn staged_path(path: &Path) -> PathBuf {
    let mut name = path.to_path_buf().into_os_string();
    name.push(format!(".{}.new", std::process::id()));
    PathBuf::from(name)
}

/// Creates `staged`, never one that exists, nor through a symbolic link.
fn create_staged(staged: &Path) -> Result<File, ReplaceError> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staged)
        .map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => ReplaceError::StagedPathTaken(staged.to_path_buf()),
            _ => ReplaceError::Failed(error),
        })
}

/// Writes `text` with `permissions` into the created file, on the disk before it is renamed.
fn fill(mut file: File, text: &str, permissions: Option<&Permissions>) -> std::io::Result<()> {
    if let Some(permissions) = permissions {
        file.set_permissions(permissions.clone())?;
    }
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests;
