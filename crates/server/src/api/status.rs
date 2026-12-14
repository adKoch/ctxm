//! `getProjectStatus`: the applied templates and every managed file's state
//! (`status::project_status`), as `ctxm status` lists them; exit 2 while a file is conflicted.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::OWN_LAYER;
use ctxm_core::status::{project_status, FileState, FileStatus};
use serde::{Deserialize, Serialize};

use super::error::CliExit;
use super::project::Project;
use super::request::Params;
use super::text::Label;
use super::{blocking, ok, refusal};
use crate::state::AppState;

/// `?project=`: the registered path, raw.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectPath {
    pub project: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectStatus {
    project: Label,
    templates: Vec<Applied>,
    files: Vec<ManagedFileStatus>,
    conflicted_files: usize,
    cli: CliExit,
}

#[derive(Serialize)]
struct Applied {
    name: Label,
    presets: Vec<Label>,
    label: Label,
    source: String,
    commit: String,
}

#[derive(Serialize)]
struct ManagedFileStatus {
    path: Label,
    state: &'static str,
    template: Label,
    /// Every template that writes the file, in the lock's order; never the own layer.
    templates: Vec<Label>,
    /// The project's own layer writes the file too (REQ-009 §2a.7): its own marker, never a
    /// template name, so the UI words it.
    own: bool,
    reason: Option<String>,
}

pub async fn get_project_status(
    State(state): State<AppState>,
    Params(query): Params<ProjectPath>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        let status = project_status(&project.files).map_err(refusal::history)?;
        let status = status.ok_or_else(|| project.not_managed())?;
        let conflicted = status.conflicted_files();
        ok(ProjectStatus {
            project: Label::of(&project.path),
            templates: status.templates.iter().map(applied).collect(),
            files: status.files.iter().map(file_status).collect(),
            conflicted_files: conflicted,
            cli: CliExit::with_conflicts(conflicted),
        })
    })
    .await
}

fn applied(template: &AppliedTemplate) -> Applied {
    Applied {
        name: Label::of(&template.name),
        presets: Label::all(&template.presets),
        label: Label::of(&template.label()),
        source: template.source.clone(),
        commit: template.pin.commit().to_string(),
    }
}

/// An unreadable file also says why (the core's message, escaped).
fn file_status(status: &FileStatus) -> ManagedFileStatus {
    let reason = match &status.state {
        FileState::Unreadable(problem) => Some(problem.to_string()),
        _ => None,
    };
    let writers = &status.file.templates;
    let templates = writers.iter().filter(|name| *name != OWN_LAYER);
    ManagedFileStatus {
        path: Label::of(&status.file.path),
        state: status.state.name(),
        template: Label::of(status.file.first_template()),
        templates: Label::all(templates),
        own: writers.iter().any(|name| name == OWN_LAYER),
        reason,
    }
}
