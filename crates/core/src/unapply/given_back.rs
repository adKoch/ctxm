//! A file only the template taken out wrote (ADR-022 §2): given back as an unapply gives back one
//! file (`file.rs`: the restore table, the original's flag included), and told as an update's
//! file, so it joins the plan of the templates left (`update::plan_taken_out`). A template taken
//! out of several always leaves (REQ-009 §6.2: `release`); a file a draft left out is held as an
//! unapply holds it (`give_back`).

use crate::history::{ManagedFile, ProjectFile, ProjectFiles, Release, ReleasedFile};
use crate::update::files::{self, FileUpdate};
use crate::update::{UpdateChange, UpdateError, UpdatedFile};

use super::error::UnapplyError;
use super::file::{self as unapplied, FileUnapply};
use super::inputs::FileInputs;
use super::plan::{UnappliedFile, UnapplyChange};

/// `update::files::GiveBack` of a draft applied: a file whose original cannot be given back is
/// held, the original kept in `.ctxm/`.
pub(crate) fn give_back(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileUpdate, UpdateError> {
    let FileUnapply { record, review } =
        unapplied::unapply(project, managed).map_err(reading_error)?;
    let record = match record {
        unapplied::Record::Released(file) => files::Record::Released(file),
        unapplied::Record::Held => files::Record::Held(managed.clone()),
    };
    Ok(told(record, review))
}

/// `update::files::GiveBack` of a template taken out of several (REQ-009 §6.2): a file whose
/// original cannot be given back (edited into a conflict, or deleted) stays as the owner left it
/// and is no longer managed, so the template leaves the lock and never comes back.
pub(super) fn release(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileUpdate, UpdateError> {
    let FileUnapply { record, review } =
        unapplied::unapply(project, managed).map_err(reading_error)?;
    let file = match record {
        unapplied::Record::Released(file) => file,
        unapplied::Record::Held => ReleasedFile {
            path: managed.path.clone(),
            file: Release::Keep,
        },
    };
    Ok(told(files::Record::Released(file), review))
}

/// The file in an update's words, with what it was worked out from.
fn told(record: files::Record, review: unapplied::Review) -> FileUpdate {
    let review = files::Review {
        file: updated_file(review.file),
        inputs: update_inputs(review.inputs),
    };
    FileUpdate { record, review }
}

/// Working out one file's unapply only reads the project and the history.
fn reading_error(error: UnapplyError) -> UpdateError {
    match error {
        UnapplyError::Project(error) => error.into(),
        UnapplyError::History(error) => error.into(),
        other => unreachable!("reading a file's unapply cannot fail with: {other}"),
    }
}

/// A file of the template taken out that an update left conflicted is refused before
/// (`refuse_conflicted`), so none given back is conflicted.
fn updated_file(file: UnappliedFile) -> UpdatedFile {
    UpdatedFile {
        path: file.path,
        change: change_of(file.change),
        merge_type: Some(file.merge_type),
        before: file.before,
        content: file.content,
        executable: file.executable,
        conflicted: false,
        risks: file.risks,
        warnings: Vec::new(),
    }
}

/// Restored and removed files leave as an update's dropped file; kept ones are reported alike.
fn change_of(change: UnapplyChange) -> UpdateChange {
    match change {
        UnapplyChange::Restore | UnapplyChange::Remove => UpdateChange::Drop,
        UnapplyChange::Unchanged => UpdateChange::Unchanged,
        UnapplyChange::Keep(_) => UpdateChange::Keep,
    }
}

/// The stored base, with its recorded flag, is what the file is given back onto.
fn update_inputs(inputs: FileInputs) -> files::FileInputs {
    let original = inputs.base.map(|bytes| ProjectFile {
        bytes,
        executable: inputs.base_executable.unwrap_or(false),
    });
    files::FileInputs {
        path: inputs.path,
        current: inputs.current,
        stored_rendered: Some(inputs.rendered),
        combined_onto: original,
    }
}
