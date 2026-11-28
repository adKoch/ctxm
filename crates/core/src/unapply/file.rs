//! What the unapply does to one managed file. A file the apply created is removed when the user
//! never edited it. One that existed before goes back to its stored base, merged with the user's
//! edits (base `rendered`, ours the file on disk, theirs the stored base; `restore.rs`), with the
//! executable flag the history recorded for it unless the user changed the flag (ADR-016). When
//! no template is left, a file the own layer writes goes back to its original with the own part
//! on it instead (`own.rs`). Whatever cannot be given back cleanly is left on disk as it is; a
//! file whose original could not be restored stays managed, so that original stays in `.ctxm/`
//! (ADR-004, REQ-001 P1).

use crate::apply::code::risks_of;
use crate::history::{ManagedFile, ProjectFile, ProjectFiles, Release, ReleasedFile};
use crate::update::merge::Sides;

use super::error::UnapplyError;
use super::inputs::{read_inputs, read_inputs_without_own, FileInputs, ReadingError};
use super::own::OwnParts;
use super::plan::{KeptReason, OriginalFlag, UnappliedFile, UnapplyChange};
use super::restore::restore;

/// One file of the unapply: what the history and the save get, and its review.
pub(super) struct FileUnapply {
    pub record: Record,
    pub review: Review,
}

pub(super) enum Record {
    /// No longer managed: both stored copies go, and the file as the release says.
    Released(ReleasedFile),
    /// Its original could not be restored: it stays in the history, copies included.
    Held,
}

/// What the review shows of one file, and what it was worked out from (for the identifier).
pub(super) struct Review {
    pub file: UnappliedFile,
    pub inputs: FileInputs,
}

/// The unapply of a file no own part is kept on: reading it only asks the project and the history.
pub(super) fn unapply(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileUnapply, ReadingError> {
    let inputs = read_inputs_without_own(project, managed)?;
    let after = After::of(&inputs);
    Ok(finish(managed, inputs, after))
}

/// `unapply`, keeping the own part `own` has for the file as plain text.
pub(super) fn unapply_keeping(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    own: &OwnParts,
) -> Result<FileUnapply, UnapplyError> {
    let inputs = read_inputs(project, managed, own)?;
    let after = After::of(&inputs);
    Ok(finish(managed, inputs, after))
}

/// The record and the review of a file that the unapply leaves as `after` says.
pub(super) fn finish(managed: &ManagedFile, inputs: FileInputs, after: After) -> FileUnapply {
    let record = record_of(&inputs, &after);
    let file = unapplied_file(managed, &inputs, after);
    FileUnapply {
        record,
        review: Review { file, inputs },
    }
}

/// The file after the unapply.
pub(super) struct After {
    pub change: UnapplyChange,
    /// `None` when it is absent.
    pub content: Option<Vec<u8>>,
    /// A restored file gets the recorded original's flag when there is one and the user left the
    /// flag as the apply wrote it; any other file keeps its own.
    pub executable: bool,
}

impl After {
    fn of(inputs: &FileInputs) -> Self {
        let Some(current) = &inputs.current else {
            return Self::deleted(inputs);
        };
        match (&inputs.plain, &inputs.base) {
            (Some(plain), _) => Self::restored(inputs, current, plain),
            (None, Some(base)) => Self::restored(inputs, current, base),
            (None, None) => Self::created(inputs, current),
        }
    }

    /// A file the apply created and the user deleted is gone as unapply wants it; one that existed
    /// before stays deleted and keeps its original in `.ctxm/`.
    fn deleted(inputs: &FileInputs) -> Self {
        let change = match inputs.base {
            Some(_) => UnapplyChange::Keep(KeptReason::Deleted),
            None => UnapplyChange::Unchanged,
        };
        Self {
            change,
            content: None,
            executable: false,
        }
    }

    fn created(inputs: &FileInputs, current: &ProjectFile) -> Self {
        if current.bytes != inputs.rendered {
            return Self::left(current, UnapplyChange::Keep(KeptReason::CreatedAndEdited));
        }
        Self {
            change: UnapplyChange::Remove,
            content: None,
            executable: false,
        }
    }

    /// No conflict markers are ever planned: a conflicted merge leaves the file as it is. Bytes
    /// that are back already are still restored when the flag is not. `back` is the original, or
    /// the plain text of the own part on it (a file the apply created: the own part alone).
    fn restored(inputs: &FileInputs, current: &ProjectFile, back: &[u8]) -> Self {
        let merged = restore(&Sides {
            path: &inputs.path,
            base: &inputs.rendered,
            ours: Some(&current.bytes),
            theirs: back,
        });
        if merged.conflicted {
            return Self::left(current, UnapplyChange::Keep(conflict_reason(inputs)));
        }
        let executable = restored_flag(inputs, current.executable);
        match merged.content {
            Some(bytes) if bytes != current.bytes || executable != current.executable => Self {
                change: UnapplyChange::Restore,
                content: Some(bytes),
                executable,
            },
            _ => Self::left(current, UnapplyChange::Unchanged),
        }
    }

    fn left(current: &ProjectFile, change: UnapplyChange) -> Self {
        Self {
            change,
            content: Some(current.bytes.clone()),
            executable: current.executable,
        }
    }
}

/// Only an original is held for a later unapply: a file the apply created has none to keep.
fn conflict_reason(inputs: &FileInputs) -> KeptReason {
    match inputs.base {
        Some(_) => KeptReason::Conflict,
        None => KeptReason::CreatedAndEdited,
    }
}

/// The recorded original's flag, unless the user changed the file's flag after the apply: that
/// is a local edit and stays (REQ-001 P3). The apply left the flag it wrote, or the original's
/// bit, as a write never clears one. Unknown keeps the file's own.
fn restored_flag(inputs: &FileInputs, current: bool) -> bool {
    match inputs.base_executable {
        Some(original) if current == (inputs.written_executable || original) => original,
        _ => current,
    }
}

fn record_of(inputs: &FileInputs, after: &After) -> Record {
    let file = match (after.change, &after.content) {
        (UnapplyChange::Keep(KeptReason::Conflict | KeptReason::Deleted), _) => {
            return Record::Held
        }
        (UnapplyChange::Restore, Some(bytes)) => Release::Restore {
            bytes: bytes.clone(),
            executable: after.executable,
            exact_flag: inputs.base_executable.is_some(),
        },
        (UnapplyChange::Remove, _) => Release::Remove,
        // Unchanged, or a file the apply created and the user edited: left as it is.
        _ => Release::Keep,
    };
    let path = inputs.path.clone();
    Record::Released(ReleasedFile { path, file })
}

fn unapplied_file(managed: &ManagedFile, inputs: &FileInputs, after: After) -> UnappliedFile {
    let risks = after.content.as_ref().map_or_else(Vec::new, |content| {
        risks_of(&managed.path, content, after.executable)
    });
    let current = inputs.current.as_ref();
    UnappliedFile {
        path: managed.path.clone(),
        change: after.change,
        merge_type: managed.merge_type,
        before: current.map(|file| file.bytes.clone()),
        executable_before: current.is_some_and(|file| file.executable),
        content: after.content,
        executable: after.executable,
        original_flag: OriginalFlag::of(managed),
        risks,
    }
}
