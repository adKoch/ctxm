//! What a whole reads of the project besides the history: the file each target is combined onto,
//! and the folders its new files need.

use crate::apply::ApplyError;
use crate::history::{missing_folders, read_base, ProjectFile, ProjectFiles};

use super::super::error::UpdateError;
use super::super::files::{Before, Decided};
use super::super::plan::UpdateChange;

/// The new fragments go onto what an apply combined them onto: a managed file's stored base
/// (none when the apply created it), so a template that did not change renders the stored
/// `rendered` copy again; a new target's file on disk.
pub(super) fn combined_onto(
    reading: &Before,
    path: &str,
) -> Result<Option<ProjectFile>, ApplyError> {
    let Some(managed) = reading.history.file(path) else {
        return Ok(reading.project.read(path)?);
    };
    let base = read_base(reading.project, managed)?;
    Ok(base.map(|bytes| ProjectFile {
        bytes,
        executable: false,
    }))
}

/// The folders the update makes for the files it creates, recorded with the apply's, so that an
/// unapply removes them too (DEF-002).
pub(super) fn created_folders(
    project: &dyn ProjectFiles,
    files: &[Decided],
) -> Result<Vec<String>, UpdateError> {
    let created = files.iter().map(|decided| &decided.update.review.file);
    let created = created.filter(|file| file.change == UpdateChange::Create);
    Ok(missing_folders(
        project,
        created.map(|file| file.path.as_str()),
    )?)
}
