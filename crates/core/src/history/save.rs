//! Composing the plan that records an apply or an update: the managed files, their stored copies
//! and the lock, written together so the history never disagrees with the project (ADR-004).

use super::error::HistoryError;
use super::layout::{copy_path, CopyKind, LOCK_PATH};
use super::lock::render_lock;
use super::model::History;
use super::plan::{FileChange, WritePlan};

/// What an apply or update produced for one managed file listed in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedFile {
    pub path: String,
    /// The bytes that go on disk.
    pub merged: Vec<u8>,
    pub base: BaseCopy,
    /// The output of this apply or update, before any local edit.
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

/// Everything an update saves besides the lock.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdatedFiles {
    /// Managed files written, as an apply writes them.
    pub written: Vec<AppliedFile>,
    /// Managed files left on disk as they are (nothing new, or deleted by the user): only their
    /// rendered copy is stored.
    pub untouched: Vec<RenderedCopy>,
    /// Files the history no longer lists.
    pub released: Vec<ReleasedFile>,
}

/// The new rendered copy of a managed file whose bytes on disk stay as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedCopy {
    pub path: String,
    pub rendered: Vec<u8>,
}

/// A file the history managed and a save stops managing (the template dropped it). Both its
/// stored copies are removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasedFile {
    pub path: String,
    pub file: Release,
}

/// What happens on disk to a released file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Release {
    /// The apply created it and nobody edited it: removed.
    Remove,
    /// It existed before the first apply: back to its base (an update: only when nobody edited
    /// it). `exact_flag` says `executable` is exactly the flag to write (the recorded original's),
    /// so `false` clears an existing bit (an unapply, ADR-016); otherwise a bit is never cleared.
    Restore {
        bytes: Vec<u8>,
        executable: bool,
        exact_flag: bool,
    },
    /// Edited or deleted by the user: left as it is.
    Keep,
}

/// The plan that writes `applied` and the whole `history`. Every applied file must be one the
/// history lists, and `base` must agree with the history's `has_base`.
pub fn compose_save(history: &History, applied: &[AppliedFile]) -> Result<WritePlan, HistoryError> {
    let files = UpdatedFiles {
        written: applied.to_vec(),
        ..UpdatedFiles::default()
    };
    compose_update(history, &files)
}

/// `compose_save` for an update: untouched files must be listed in the history, released ones
/// must not.
pub fn compose_update(history: &History, files: &UpdatedFiles) -> Result<WritePlan, HistoryError> {
    let mut changes = vec![lock_change(Some(history))?];
    for file in &files.written {
        changes.extend(changes_for(history, file)?);
    }
    for file in &files.untouched {
        changes.push(untouched_change(history, file)?);
    }
    for file in &files.released {
        changes.extend(release_changes(history, file)?);
    }
    Ok(WritePlan::new(changes)?)
}

/// The plan of an unapply: `released` files leave the history as in an update, and `after` is
/// the history that is left. `None` removes the lock too, so nothing of the history stays; each
/// `freed` folder (`freed_folders`) goes too, if it is empty once the files are written.
pub fn compose_unapply(
    after: Option<&History>,
    released: &[ReleasedFile],
    freed: Vec<String>,
) -> Result<WritePlan, HistoryError> {
    let removed = History::default();
    let mut changes = vec![lock_change(after)?];
    for file in released {
        changes.extend(release_changes(after.unwrap_or(&removed), file)?);
    }
    Ok(WritePlan::new(changes)?.removing_empty_folders(freed)?)
}

/// The lock written as `history`, or removed when there is none.
fn lock_change(history: Option<&History>) -> Result<FileChange, HistoryError> {
    let Some(history) = history else {
        return Ok(FileChange::remove(LOCK_PATH));
    };
    let lock = render_lock(history)?;
    Ok(FileChange::write(LOCK_PATH, lock.into_bytes(), false))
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
    let managed = history.file(path).ok_or_else(|| not_listed(path))?;
    if managed.has_base != applied.base.exists() {
        return Err(inconsistent(path, "base copy and has_base disagree"));
    }
    Ok(managed.executable)
}

fn untouched_change(history: &History, file: &RenderedCopy) -> Result<FileChange, HistoryError> {
    let path = file.path.as_str();
    history.file(path).ok_or_else(|| not_listed(path))?;
    Ok(copy_change(CopyKind::Rendered, path, &file.rendered))
}

/// Both stored copies go (a copy that is not there is no error), and the file as `file` says.
fn release_changes(
    history: &History,
    released: &ReleasedFile,
) -> Result<Vec<FileChange>, HistoryError> {
    let path = released.path.as_str();
    if history.file(path).is_some() {
        return Err(inconsistent(path, "is released but still in the history"));
    }
    let mut changes = vec![
        FileChange::remove(&copy_path(CopyKind::Rendered, path)),
        FileChange::remove(&copy_path(CopyKind::Base, path)),
    ];
    match &released.file {
        Release::Remove => changes.push(FileChange::remove(path)),
        Release::Restore {
            bytes,
            executable,
            exact_flag,
        } => changes.push(match (*exact_flag, *executable) {
            (true, false) => FileChange::restore_plain(path, bytes.clone()),
            _ => FileChange::write(path, bytes.clone(), *executable),
        }),
        Release::Keep => {}
    }
    Ok(changes)
}

fn copy_change(kind: CopyKind, path: &str, bytes: &[u8]) -> FileChange {
    FileChange::write(&copy_path(kind, path), bytes.to_vec(), false)
}

fn not_listed(path: &str) -> HistoryError {
    inconsistent(path, "is not in the history")
}

fn inconsistent(path: &str, reason: &'static str) -> HistoryError {
    let path = path.to_string();
    HistoryError::Inconsistent { path, reason }
}
