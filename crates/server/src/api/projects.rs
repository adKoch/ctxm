//! `listProjects`: every project the registry lists (`Registry::every_project`), with its
//! templates; a folder that is gone is `missing` (ADR-004), as `update --all` flags it.

use std::path::Path;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::registry::RegisteredProject;
use serde::Serialize;

use super::project::read_registry;
use super::request::{NoParameters, Params};
use super::text::Label;
use super::{blocking, ok};
use crate::state::AppState;

#[derive(Serialize)]
struct ProjectList {
    projects: Vec<ProjectSummary>,
}

#[derive(Serialize)]
struct ProjectSummary {
    path: Label,
    templates: Vec<Label>,
    presence: &'static str,
}

pub async fn list_projects(State(state): State<AppState>, _: Params<NoParameters>) -> Response {
    blocking(move || {
        let registry = read_registry(&state)?;
        let projects = registry.every_project().iter().map(summary).collect();
        ok(ProjectList { projects })
    })
    .await
}

fn summary(project: &RegisteredProject) -> ProjectSummary {
    let presence = if Path::new(project.path).is_dir() {
        "present"
    } else {
        "missing"
    };
    ProjectSummary {
        path: Label::of(project.path),
        templates: project
            .templates
            .iter()
            .map(|name| Label::of(name))
            .collect(),
        presence,
    }
}
