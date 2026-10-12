//! What the unapply does to one managed file. A file the apply created is removed when the user
//! never edited it. One that existed before goes back to its stored base, merged with the user's
//! edits (base `rendered`, ours the file on disk, theirs the stored base; `restore.rs`), with the
//! executable flag the history recorded for it unless the user changed the flag (ADR-016).
//! Whatever cannot be given back cleanly is left on
//! disk as it is; a file whose original could not be restored stays managed, so that original
//! stays in `.ctxm/` (ADR-004, REQ-001 P1).

use crate::apply::code::risks_of;
use crate::history::{
    read_base, read_rendered, ManagedFile, ProjectFile, ProjectFiles, Release, ReleasedFile,
};
use crate::update::merge::Sides;

use super::error::UnapplyError;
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

pub(super) struct FileInputs {
    pub path: String,
    /// The file on disk.
    pub current: Option<ProjectFile>,
    pub rendered: Vec<u8>,
    /// The original; `None` when the apply created the file.
    pub base: Option<Vec<u8>>,
    /// The original's executable flag; `None` when there is no original or it was not recorded.
    pub base_executable: Option<bool>,
    /// The flag the apply wrote the file with (the lock's `executable`, hashed with the lock).
    pub written_executable: bool,
}

pub(super) fn unapply(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileUnapply, UnapplyError> {
    let inputs = FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        rendered: read_rendered(project, managed)?,
        base: read_base(project, managed)?,
        base_executable: managed.base_executable,
        written_executable: managed.executable,
    };
    let after = After::of(&inputs);
    let record = record_of(&inputs, &after);
    let file = unapplied_file(managed, &inputs, after);
    Ok(FileUnapply {
        record,
        review: Review { file, inputs },
    })
}

/// The file after the unapply.
struct After {
    change: UnapplyChange,
    /// `None` when it is absent.
    content: Option<Vec<u8>>,
    /// A restored file gets the recorded original's flag when there is one and the user left the
    /// flag as the apply wrote it; any other file keeps its own.
    executable: bool,
}

impl After {
    fn of(inputs: &FileInputs) -> Self {
        let Some(current) = &inputs.current else {
            return Self::deleted(inputs);
        };
        match &inputs.base {
            Some(base) => Self::restored(inputs, current, base),
            None => Self::created(inputs, current),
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
    /// that are back already are still restored when the flag is not.
    fn restored(inputs: &FileInputs, current: &ProjectFile, base: &[u8]) -> Self {
        let merged = restore(&Sides {
            path: &inputs.path,
            base: &inputs.rendered,
            ours: Some(&current.bytes),
            theirs: base,
        });
        if merged.conflicted {
            return Self::left(current, UnapplyChange::Keep(KeptReason::Conflict));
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
            original_flag: inputs.base_executable.is_some(),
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
