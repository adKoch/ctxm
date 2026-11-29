//! A file replaced all or nothing (`.claude/rules/cli.md` 10): the new text goes to a new file
//! beside it, on the disk before it is renamed into place, so an interrupted or failed write
//! leaves the old file whole. The registry and the config file are written this way.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::error::shown;

/// Replaces `path` with `text`; the new file gets `permissions` when given. On a failure `path`
/// is as it was, and the staged file is removed only when this run created it: anything already
/// at the staged path (a left-over, or a planted file, link or folder) is refused and kept.
pub fn replace(path: &Path, text: &str, permissions: Option<&Permissions>) -> std::io::Result<()> {
    let staged = staged_path(path);
    let file = create_staged(&staged)?;
    let replaced = fill(file, text, permissions).and_then(|()| fs::rename(&staged, path));
    if replaced.is_err() {
        let _ = fs::remove_file(&staged);
    }
    replaced
}

/// Unique per process, so two `ctxm` runs never write the same staged file.
fn staged_path(path: &Path) -> PathBuf {
    let mut name = path.to_path_buf().into_os_string();
    name.push(format!(".{}.new", std::process::id()));
    PathBuf::from(name)
}

/// Creates `staged`, never one that exists, nor through a symbolic link.
fn create_staged(staged: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staged)
        .map_err(|error| in_the_way(staged, error))
}

/// The error of a failed create: what is in the way is named, as the user must remove it.
fn in_the_way(staged: &Path, error: std::io::Error) -> std::io::Error {
    if error.kind() != ErrorKind::AlreadyExists {
        return error;
    }
    let reason = format!(
        "the staged file {} is already there; remove it and try again",
        shown(staged)
    );
    std::io::Error::new(ErrorKind::AlreadyExists, reason)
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
