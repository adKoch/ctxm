//! Taking a file's original back as it was (`ctxm unapply --take-original <file>`, ADR-016): the
//! stored base byte for byte, with the executable flag recorded at the first apply, whatever the
//! user changed since. The user's edits to the file are discarded, so the review shows them
//! before anything is written; the file then leaves the history like any released file.

use crate::history::{ManagedFile, ProjectFiles};

use super::error::UnapplyError;
use super::file::{finish, After, FileUnapply};
use super::inputs::{read_inputs, FileInputs};
use super::own::OwnParts;
use super::plan::UnapplyChange;

/// A file the apply created has no original to take: refused, so it is never taken for empty.
pub(super) fn take(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileUnapply, UnapplyError> {
    if !managed.has_base {
        return Err(UnapplyError::NoOriginal(managed.path.clone()));
    }
    let inputs = read_inputs(project, managed, &OwnParts::none())?;
    let after = taken(&inputs);
    Ok(finish(managed, inputs, after))
}

/// The original with its recorded flag; an unknown flag (an older lock) keeps the file's own.
fn taken(inputs: &FileInputs) -> After {
    let original = inputs.base.clone().unwrap_or_default();
    let current = inputs.current.as_ref();
    let own_flag = current.is_some_and(|file| file.executable);
    let executable = inputs.base_executable.unwrap_or(own_flag);
    let back_already =
        current.is_some_and(|file| file.bytes == original && file.executable == executable);
    let change = if back_already {
        UnapplyChange::Unchanged
    } else {
        UnapplyChange::Restore
    };
    After {
        change,
        content: Some(original),
        executable,
    }
}
