//! Composing the plan that records an apply: the managed files, their stored copies and the lock,
//! written together so the history never disagrees with the project (ADR-004).

use super::error::HistoryError;
use super::layout::{copy_path, CopyKind, LOCK_PATH};
use super::lock::render_lock;
use super::model::History;
use super::plan::{FileChange, WritePlan};

/// What an apply produced for one managed file listed in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedFile {
    pub path: String,
    /// The bytes that go on disk.
    pub merged: Vec<u8>,
    pub base: BaseCopy,
    /// The output of this apply, before any local edit.
    pub rendered: Vec<u8>,
}

/// What happens to the stored `base` copy of a file in a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseCopy {
    /// The apply created the file: there is no base (`has_base` is false).
    None,
    /// An update: the stored base stays as it is, and need not be read back.
    Keep,
    /// The file as it was before the first apply, stored now.
    Store(Vec<u8>),
}

impl BaseCopy {
    fn exists(&self) -> bool {
        !matches!(self, Self::None)
    }
}

/// The plan that writes `applied` and the whole `history`. Every applied file must be one the
/// history lists, and `base` must agree with the history's `has_base`.
pub fn compose_save(history: &History, applied: &[AppliedFile]) -> Result<WritePlan, HistoryError> {
    let lock = render_lock(history)?;
    let mut changes = vec![FileChange::write(LOCK_PATH, lock.into_bytes(), false)];
    for file in applied {
        changes.extend(changes_for(history, file)?);
    }
    Ok(WritePlan::new(changes)?)
}

fn changes_for(history: &History, applied: &AppliedFile) -> Result<Vec<FileChange>, HistoryError> {
    let path = applied.path.as_str();
    let executable = check_listed(history, applied)?;
    let mut changes = vec![
        FileChange::write(path, applied.merged.clone(), executable),
        copy_change(CopyKind::Rendered, path, &applied.rendered),
    ];
    if let BaseCopy::Store(bytes) = &applied.base {
        changes.push(copy_change(CopyKind::Base, path, bytes));
    }
    Ok(changes)
}

/// Returns the executable flag the history records for the file.
fn check_listed(history: &History, applied: &AppliedFile) -> Result<bool, HistoryError> {
    let path = applied.path.as_str();
    let managed = history
        .file(path)
        .ok_or_else(|| inconsistent(path, "is not in the history"))?;
    if managed.has_base != applied.base.exists() {
        return Err(inconsistent(path, "base copy and has_base disagree"));
    }
    Ok(managed.executable)
}

fn copy_change(kind: CopyKind, path: &str, bytes: &[u8]) -> FileChange {
    FileChange::write(&copy_path(kind, path), bytes.to_vec(), false)
}

fn inconsistent(path: &str, reason: &'static str) -> HistoryError {
    let path = path.to_string();
    HistoryError::Inconsistent { path, reason }
}
