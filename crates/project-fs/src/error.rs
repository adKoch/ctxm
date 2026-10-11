//! Turns a file-system failure into the port's error, naming the project path.

use std::io;

use ctxm_core::history::ProjectError;

pub(crate) fn failed(path: &str, error: &io::Error) -> ProjectError {
    ProjectError::Failed {
        path: path.to_string(),
        message: error.to_string(),
    }
}
