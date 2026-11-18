//! What the unapply of one file is worked out from: the file on disk and the history's record and
//! copies of it. The plan's identifier hashes them (`identity.rs`).

use crate::history::{read_base, read_rendered, ManagedFile, ProjectFile, ProjectFiles};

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

pub(super) fn read_inputs(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    own: &OwnParts,
) -> Result<FileInputs, UnapplyError> {
    let base = read_base(project, managed)?;
    Ok(FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        rendered: read_rendered(project, managed)?,
        plain: own.plain(managed, original(&base, managed))?,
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
