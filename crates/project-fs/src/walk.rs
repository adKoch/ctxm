//! Looks at a project path without ever following a symlink (ADR-008).

use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::Path;

use ctxm_core::history::ProjectError;

use crate::error::failed;

pub(crate) enum Found {
    Missing,
    File(Metadata),
}

/// Walks the path from the project root, one `lstat` per component. A symlink anywhere, the
/// last component included, is refused; so is a folder where the file is, or a file where a
/// folder is needed.
pub(crate) fn inspect(root: &Path, path: &str) -> Result<Found, ProjectError> {
    let mut walked = root.to_path_buf();
    let mut segments = path.split('/').peekable();
    while let Some(segment) = segments.next() {
        walked.push(segment);
        let metadata = match fs::symlink_metadata(&walked) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Found::Missing),
            Err(error) => return Err(failed(path, &error)),
        };
        let is_last = segments.peek().is_none();
        check_component(path, &metadata, is_last)?;
        if is_last {
            return Ok(Found::File(metadata));
        }
    }
    Ok(Found::Missing)
}

/// Whether a real folder is at `path`, walked as `inspect` walks: a symlink anywhere is refused,
/// so is a file where a folder is.
pub(crate) fn is_folder(root: &Path, path: &str) -> Result<bool, ProjectError> {
    let mut walked = root.to_path_buf();
    for segment in path.split('/') {
        walked.push(segment);
        let metadata = match fs::symlink_metadata(&walked) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(failed(path, &error)),
        };
        check_component(path, &metadata, false)?;
    }
    Ok(true)
}

fn check_component(path: &str, metadata: &Metadata, is_last: bool) -> Result<(), ProjectError> {
    let kind = metadata.file_type();
    if kind.is_symlink() {
        return Err(ProjectError::ThroughSymlink(path.to_string()));
    }
    let fits = if is_last {
        kind.is_file()
    } else {
        kind.is_dir()
    };
    if fits {
        Ok(())
    } else {
        Err(ProjectError::NotAFile(path.to_string()))
    }
}
