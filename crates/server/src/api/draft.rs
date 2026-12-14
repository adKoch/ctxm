//! `getDraftPreview`: what applying the project's draft would write, read-only (REQ-009 §2.4,
//! §2a.2, §2a.7). The preview is the one `ctxm draft show` prints (`draft::preview_draft`, the
//! plan an apply runs) at the library's current commit with the project built-ins the CLI gives
//! after `-C <project>`, so its identifier is the one `ctxm apply --yes <planId>` applies. The
//! web UI never writes a draft; nothing is written.

mod previewed;

use std::path::Path;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use ctxm_core::draft::{preview_draft, read_draft, Draft, DraftPreview, PreviewRequest};
use ctxm_core::library::{escaped, Library};
use ctxm_core::rendering::ProjectBuiltins;
use serde::Serialize;

use super::clashes::Clashes;
use super::library::open_library;
use super::presets::TemplateInstanceAnswer;
use super::project::Project;
use super::request::Params;
use super::status::ProjectPath;
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;
use previewed::PreviewedFile;

/// The library section a draft is planned from, as `ctxm draft show` plans it.
const SOURCE: &str = "local";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DraftPreviewAnswer {
    project: Label,
    templates: Vec<Label>,
    instances: Vec<TemplateInstanceAnswer>,
    own: Vec<Label>,
    draft_commit: String,
    commit: String,
    library_changed: bool,
    changed_templates: Vec<Label>,
    plan_id: String,
    files: Vec<PreviewedFile>,
    clashes: Clashes,
}

pub async fn get_draft_preview(
    State(state): State<AppState>,
    Params(query): Params<ProjectPath>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        let draft = read_draft(&project.files).map_err(refusal::draft)?;
        let draft = draft.ok_or_else(|| no_draft(&project))?;
        let preview = previewed(&state, &project, &draft)?;
        ok(answer(&project, &draft, preview))
    })
    .await
}

/// The preview at the library's current commit.
fn previewed(state: &AppState, project: &Project, draft: &Draft) -> Result<DraftPreview, ApiError> {
    let library = open_library(state)?;
    let builtins = ProjectBuiltins::of_folder(Path::new(&project.path));
    let request = PreviewRequest {
        draft,
        source: SOURCE,
        commit: &library.commit(),
        project: &builtins,
    };
    preview_draft(Library::of(&library), &project.files, &request).map_err(refusal::preview)
}

fn answer(project: &Project, draft: &Draft, preview: DraftPreview) -> DraftPreviewAnswer {
    let own = draft.own.iter().map(|fragment| Label::of(&fragment.target));
    DraftPreviewAnswer {
        project: Label::of(&project.path),
        templates: Label::all(&draft.template_labels()),
        instances: draft
            .instances
            .iter()
            .map(TemplateInstanceAnswer::of_draft)
            .collect(),
        own: own.collect(),
        library_changed: preview.library_changed(),
        changed_templates: Label::all(&preview.changed_templates),
        draft_commit: preview.draft_commit,
        commit: preview.commit,
        clashes: Clashes::of(&preview.clashes),
        plan_id: preview.id,
        files: preview.files.iter().map(PreviewedFile::of).collect(),
    }
}

fn no_draft(project: &Project) -> ApiError {
    let message = format!(
        "there is no draft in `{}`; start one with `ctxm draft add <template>`",
        escaped(&project.path)
    );
    ApiError::new(StatusCode::CONFLICT, "no-draft", message)
}
