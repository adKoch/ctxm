//! What the unapply of one file is worked out from: the file on disk and the history's record and
//! copies of it. The plan's identifier hashes them (`identity.rs`).

use crate::history::{read_base, read_rendered, ManagedFile, ProjectFile, ProjectFiles};

use super::error::UnapplyError;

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

pub(super) fn read_inputs(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
) -> Result<FileInputs, UnapplyError> {
    Ok(FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        rendered: read_rendered(project, managed)?,
        base: read_base(project, managed)?,
        base_executable: managed.base_executable,
        written_executable: managed.executable,
    })
}
