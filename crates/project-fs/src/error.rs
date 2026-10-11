//! Turns a file-system failure into the port's error, naming the project path.

use std::io;

use ctxm_core::history::ProjectError;

/// A failure while writing a plan (checking its paths included): nothing was changed.
pub(crate) fn failed(path: &str, error: &io::Error) -> ProjectError {
    ProjectError::Failed {
        path: path.to_string(),
        message: error.to_string(),
    }
}

/// A failure while reading a file for `read`.
pub(crate) fn unreadable(path: &str, error: &io::Error) -> ProjectError {
    ProjectError::ReadFailed {
        path: path.to_string(),
        message: error.to_string(),
    }
}

/// The path walk, shared with writing, reports a failed `lstat` as `Failed`; in `read` it says
/// read instead. Refusals (a symlink, a folder) stay as they are.
pub(crate) fn as_read(error: ProjectError) -> ProjectError {
    match error {
        ProjectError::Failed { path, message } => ProjectError::ReadFailed { path, message },
        other => other,
    }
}
