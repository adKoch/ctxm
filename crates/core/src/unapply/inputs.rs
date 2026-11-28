//! What the unapply of one file is worked out from: the file on disk and the history's record and
//! copies of it. The plan's identifier hashes them (`identity.rs`).

use crate::apply::ApplyError;
use crate::history::{
    read_base, read_rendered, HistoryError, ManagedFile, ProjectError, ProjectFile, ProjectFiles,
};

use super::error::UnapplyError;
use super::own::OwnParts;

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
    /// The original with the project's own part on it, when no template is left and the own
    /// layer writes the file (`own.rs`): what the file is given back to instead of `base`.
    pub plain: Option<Vec<u8>>,
}

/// Why a file's inputs could not be read: the project or the history refused.
pub(super) enum ReadingError {
    Project(ProjectError),
    History(HistoryError),
}

impl From<ProjectError> for ReadingError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl From<HistoryError> for ReadingError {
    fn from(error: HistoryError) -> Self {
        Self::History(error)
    }
}

impl From<ReadingError> for UnapplyError {
    fn from(error: ReadingError) -> Self {
        match error {
            ReadingError::Project(error) => Self::Project(error),
            ReadingError::History(error) => Self::History(error),
        }
    }
}

impl From<ReadingError> for ApplyError {
    fn from(error: ReadingError) -> Self {
        match error {
            ReadingError::Project(error) => error.into(),
            ReadingError::History(error) => error.into(),
        }
    }
}

/// The inputs with the own layer's part on the original as `own` has it.
pub(super) fn read_inputs(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    own: &OwnParts,
) -> Result<FileInputs, UnapplyError> {
    let inputs = read_inputs_without_own(project, managed)?;
    let plain = own.plain(managed, original(&inputs.base, managed))?;
    Ok(FileInputs { plain, ..inputs })
}

/// The inputs of a file that has no own part on it: reading only asks the project and the history.
pub(super) fn read_inputs_without_own(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileInputs, ReadingError> {
    let base = read_base(project, managed)?;
    Ok(FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        rendered: read_rendered(project, managed)?,
        plain: None,
        base,
        base_executable: managed.base_executable,
        written_executable: managed.executable,
    })
}

fn original(base: &Option<Vec<u8>>, managed: &ManagedFile) -> Option<ProjectFile> {
    base.as_ref().map(|bytes| ProjectFile {
        bytes: bytes.clone(),
        executable: managed.base_executable.unwrap_or(false),
    })
}
