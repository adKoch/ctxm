//! Reading the history back through the port.

use super::error::HistoryError;
use super::layout::{copy_path, CopyKind, LOCK_PATH};
use super::lock::parse_lock;
use super::model::History;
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

/// The stored `base` or `rendered` copy of a managed file, or `None` when there is none.
pub fn read_copy(
    files: &dyn ProjectFiles,
    kind: CopyKind,
    path: &str,
) -> Result<Option<Vec<u8>>, HistoryError> {
    let copy = files.read(&copy_path(kind, path))?;
    Ok(copy.map(|file| file.bytes))
}
