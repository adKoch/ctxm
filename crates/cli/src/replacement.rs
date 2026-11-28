//! A file replaced all or nothing (`.claude/rules/cli.md` 10): the new text goes to a new file
//! beside it, on the disk before it is renamed into place, so an interrupted or failed write
//! leaves the old file whole. The registry and the config file are written this way.

use std::fs::{self, OpenOptions, Permissions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Replaces `path` with `text`; the new file gets `permissions` when given. On a failure the
/// staged file is removed and `path` is as it was.
pub fn replace(path: &Path, text: &str, permissions: Option<&Permissions>) -> std::io::Result<()> {
    let staged = staged_path(path);
    let replaced = write_new(&staged, text, permissions).and_then(|()| fs::rename(&staged, path));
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

/// Creates `path` (never one that exists, nor through a symbolic link) with `text`, on the disk
/// before it is renamed.
fn write_new(path: &Path, text: &str, permissions: Option<&Permissions>) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions.clone())?;
    }
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
