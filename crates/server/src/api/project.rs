//! A project a request names: only one the registry lists, exactly as it lists it, is ever read
//! or written (`docs/api/README.md`, Projects). Any other path is `not-registered` before a file is
//! touched.

use std::path::Path;

use axum::http::StatusCode;
use ctxm_core::history::{load_history, History};
use ctxm_core::library::escaped;
use ctxm_core::registry::Registry;
use ctxm_project_fs::ProjectDir;

use super::{refusal, ApiError};
use crate::state::AppState;

/// A registered project whose folder is there.
pub struct Project {
    /// The absolute path as the registry lists it.
    pub path: String,
    pub files: ProjectDir,
}

impl Project {
    /// The project at `path`, once the registry lists it and its folder is there.
    pub fn registered(state: &AppState, path: &str) -> Result<Self, ApiError> {
        let registry = read_registry(state)?;
        if !registry
            .every_project()
            .iter()
            .any(|listed| listed.path == path)
        {
            return Err(not_registered(path));
        }
        if !Path::new(path).is_dir() {
            return Err(missing(path));
        }
        Ok(Self {
            path: path.to_string(),
            files: ProjectDir::new(path),
        })
    }

    /// The project's history; a folder without `.ctxm/ctxm.lock` is not managed.
    pub fn history(&self) -> Result<History, ApiError> {
        let history = load_history(&self.files).map_err(refusal::history)?;
        history.ok_or_else(|| self.not_managed())
    }

    pub fn not_managed(&self) -> ApiError {
        let message = format!(
            "`{}` is not managed by ctxm: it has no .ctxm/ctxm.lock",
            escaped(&self.path)
        );
        ApiError::new(StatusCode::CONFLICT, "not-managed", message)
    }
}

pub fn read_registry(state: &AppState) -> Result<Registry, ApiError> {
    let read = state.registry().read();
    read.map_err(|message| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "registry-unreadable",
            message,
        )
    })
}

fn not_registered(path: &str) -> ApiError {
    let message = format!("`{}` is not a registered project", escaped(path));
    ApiError::new(StatusCode::NOT_FOUND, "not-registered", message)
}

fn missing(path: &str) -> ApiError {
    let message = format!(
        "the registered project `{}` is gone: its folder is missing",
        escaped(path)
    );
    ApiError::new(StatusCode::CONFLICT, "missing", message)
}
