//! What the unapply does to one managed file: what becomes of it (`after.rs`), what the history
//! keeps of it, and what the review shows. A file whose original could not be restored stays
//! managed, so that original stays in `.ctxm/` (ADR-004, REQ-001 P1).

use crate::apply::code::risks_of;
use crate::history::{ManagedFile, ProjectFiles, Release, ReleasedFile};

use super::after::After;
use super::error::UnapplyError;
use super::inputs::{read_inputs, read_inputs_without_own, FileInputs, ReadingError};
use super::own::OwnParts;
use super::plan::{KeptReason, OriginalFlag, UnappliedFile, UnapplyChange};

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

/// The unapply of a file no own part is kept on: reading it only asks the project and the
/// history.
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
