//! Reading the history back through the port.

use super::error::HistoryError;
use super::layout::{copy_path, CopyKind, LOCK_PATH};
use super::lock::parse_lock;
use super::model::{History, ManagedFile};
use super::port::ProjectFiles;

/// The project's history, or `None` when it has no `.ctxm/ctxm.lock` (a fresh clone without
/// `.ctxm/` treats its files as unmanaged, ADR-004).
pub fn load_history(files: &dyn ProjectFiles) -> Result<Option<History>, HistoryError> {
    let Some(lock) = files.read(LOCK_PATH)? else {
        return Ok(None);
    };
    let text = String::from_utf8(lock.bytes)
        .map_err(|_| HistoryError::Unreadable("the file is not UTF-8 text".to_string()))?;
    parse_lock(&text).map(Some)
}

/// The file as it was before the first apply. `None` means only that the apply created the
/// file (`has_base` is false); a base the lock promises but `.ctxm/` lacks is `MissingCopy`,
/// so a lost copy is never mistaken for "created by ctxm" and the user's file removed.
pub fn read_base(
    files: &dyn ProjectFiles,
    file: &ManagedFile,
) -> Result<Option<Vec<u8>>, HistoryError> {
    if !file.has_base {
        return Ok(None);
    }
    read_stored(files, CopyKind::Base, &file.path).map(Some)
}

/// The output of the last apply; every managed file has one.
pub fn read_rendered(
    files: &dyn ProjectFiles,
    file: &ManagedFile,
) -> Result<Vec<u8>, HistoryError> {
    read_stored(files, CopyKind::Rendered, &file.path)
}

fn read_stored(
    files: &dyn ProjectFiles,
    kind: CopyKind,
    path: &str,
) -> Result<Vec<u8>, HistoryError> {
    match files.read(&copy_path(kind, path))? {
        Some(copy) => Ok(copy.bytes),
        None => Err(missing(kind, path)),
    }
}

fn missing(kind: CopyKind, path: &str) -> HistoryError {
    let copy = match kind {
        CopyKind::Base => "base",
        CopyKind::Rendered => "rendered",
    };
    let path = path.to_string();
    HistoryError::MissingCopy { copy, path }
}
