//! What the unapply does to one managed file. A file the apply created is removed when the user
//! never edited it. One that existed before goes back to its stored base, merged with the user's
//! edits (base `rendered`, ours the file on disk, theirs the stored base). Whatever cannot be given
//! back cleanly is left on disk as it is; a file whose original could not be restored stays
//! managed, so that original stays in `.ctxm/` (ADR-004, REQ-001 P1).

use crate::apply::code::risks_of;
use crate::history::{
    read_base, read_rendered, ManagedFile, ProjectFile, ProjectFiles, Release, ReleasedFile,
};
use crate::update::merge::{merge_file, Sides};

use super::error::UnapplyError;
use super::plan::{KeptReason, UnappliedFile, UnapplyChange};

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
    };
    let after = After::of(&inputs);
    let record = record_of(&inputs.path, &after);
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
    /// The file's own flag: the original's is not stored, and a write never clears a bit.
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

    /// No conflict markers are ever planned: a conflicted merge leaves the file as it is.
    fn restored(inputs: &FileInputs, current: &ProjectFile, base: &[u8]) -> Self {
        let merged = merge_file(&Sides {
            path: &inputs.path,
            base: &inputs.rendered,
            ours: Some(&current.bytes),
            theirs: base,
        });
        match merged.content {
            _ if merged.conflicted => {
                Self::left(current, UnapplyChange::Keep(KeptReason::Conflict))
            }
            Some(content) if content != current.bytes => Self {
                change: UnapplyChange::Restore,
                content: Some(content),
                executable: current.executable,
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

fn record_of(path: &str, after: &After) -> Record {
    let file = match (after.change, &after.content) {
        (UnapplyChange::Keep(KeptReason::Conflict | KeptReason::Deleted), _) => {
            return Record::Held
        }
        (UnapplyChange::Restore, Some(bytes)) => Release::Restore {
            bytes: bytes.clone(),
            executable: after.executable,
        },
        (UnapplyChange::Remove, _) => Release::Remove,
        // Unchanged, or a file the apply created and the user edited: left as it is.
        _ => Release::Keep,
    };
    let path = path.to_string();
    Record::Released(ReleasedFile { path, file })
}

fn unapplied_file(managed: &ManagedFile, inputs: &FileInputs, after: After) -> UnappliedFile {
    let risks = after.content.as_ref().map_or_else(Vec::new, |content| {
        risks_of(&managed.path, content, after.executable)
    });
    UnappliedFile {
        path: managed.path.clone(),
        change: after.change,
        merge_type: managed.merge_type,
        before: inputs.current.as_ref().map(|file| file.bytes.clone()),
        content: after.content,
        executable: after.executable,
        risks,
    }
}
