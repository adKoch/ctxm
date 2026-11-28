//! What one managed file is after the unapply, from its inputs. A file the apply created is
//! removed when the user never edited it. One that existed before goes back to its stored base,
//! merged with the user's edits (base `rendered`, ours the file on disk, theirs the stored base;
//! `restore.rs`), with the executable flag the history recorded for it unless the user changed
//! the flag (ADR-016). When no template is left, a file the own layer writes goes back to its
//! original with the own part on it instead (`own.rs`). Whatever cannot be given back cleanly is
//! left on disk as it is.

use crate::history::ProjectFile;
use crate::update::merge::Sides;

use super::inputs::FileInputs;
use super::plan::{KeptReason, UnapplyChange};
use super::restore::restore;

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
    pub(super) fn of(inputs: &FileInputs) -> Self {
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
