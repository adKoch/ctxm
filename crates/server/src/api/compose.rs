//! `composeTemplate`: a new template joining others, by link (`compose_link`) or by copy
//! (`compose_copy`), stored as one library commit by `LibraryWriter::store_copy`. Nothing is
//! stored after a refusal; no project file is touched.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    compose_copy, compose_link, CopyPlan, CopyRequest, LibraryWriter, LinkRequest, Manifest,
};
use ctxm_library_git::GitLibrary;
use serde::{Deserialize, Serialize};

use super::library::open_library;
use super::request::Body;
use super::text::Label;
use super::{blocking, created, refusal, ApiError};
use crate::state::AppState;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComposeRequest {
    name: String,
    join: Join,
    sources: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Join {
    Link,
    Copy,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Composed {
    template: Label,
    join: Join,
    commit: String,
    forked_from: Vec<Label>,
}

pub async fn compose_template(
    State(state): State<AppState>,
    Body(request): Body<ComposeRequest>,
) -> Response {
    blocking(move || {
        let _writing = state.writing();
        let library = open_library(&state)?;
        let plan = compose(&library, &request)?;
        let commit = library.store_copy(&plan).map_err(refusal::writing)?;
        created(Composed {
            template: Label::of(&plan.template),
            join: request.join,
            commit,
            forked_from: Label::all(&recorded_forks(&plan)?),
        })
    })
    .await
}

fn compose(library: &GitLibrary, request: &ComposeRequest) -> Result<CopyPlan, ApiError> {
    let composed = match request.join {
        Join::Link => compose_link(
            library,
            &LinkRequest {
                name: request.name.clone(),
                sources: request.sources.clone(),
            },
        ),
        Join::Copy => compose_copy(
            library,
            &CopyRequest {
                name: request.name.clone(),
                sources: request.sources.clone(),
                commit: library.commit(),
            },
        ),
    };
    composed.map_err(refusal::copy)
}

/// What the stored `template.toml` records in `forked-from` (empty for a link), read back from
/// the plan rather than made again here.
fn recorded_forks(plan: &CopyPlan) -> Result<Vec<String>, ApiError> {
    let manifest = Manifest::parse(&plan.template, &plan.manifest).map_err(refusal::library)?;
    Ok(manifest.forked_from)
}
