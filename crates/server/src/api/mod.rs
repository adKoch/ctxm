//! The operations of the API contract (`docs/api/openapi.yaml`), each a thin wiring of the local
//! adapters to the core function the contract names (table: `docs/api/README.md`). The core is
//! synchronous, so each request runs it on the blocking pool.

mod author;
mod clashes;
mod compose;
mod conflict;
mod description;
mod diff;
mod draft;
mod editable;
mod error;
mod fragment;
mod incoming;
mod library;
mod lineage;
mod presets;
mod preview;
mod project;
mod projects;
mod refusal;
mod request;
mod resolution;
mod status;
mod template;
mod text;
mod versions;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Serialize;

pub use error::ApiError;

use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    library_routes()
        .merge(project_routes())
        .fallback(unknown)
        .method_not_allowed_fallback(unknown)
}

fn library_routes() -> Router<AppState> {
    Router::new()
        .route("/library", get(library::get_library))
        .route("/templates", get(library::list_templates))
        .route("/templates/detail", get(template::get_template))
        .route("/templates/preview", get(preview::preview_template))
        .route("/templates/versions", get(versions::list_template_versions))
        .route("/templates/compose", post(compose::compose_template))
        .route(
            "/templates/description",
            post(description::set_template_description),
        )
        .route("/fragments", get(fragment::get_fragment))
        .merge(author_routes())
}

/// The template editor's read, its check of a draft and its two writes (REQ-004, ADR-019).
fn author_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/templates/edit",
            get(editable::get_template_for_editing).post(author::save_template),
        )
        .route("/templates/new", post(author::create_template))
        .route("/templates/check", post(author::check_template))
}

fn project_routes() -> Router<AppState> {
    Router::new()
        .route("/projects", get(projects::list_projects))
        .route("/projects/status", get(status::get_project_status))
        .route("/projects/diff", get(diff::get_local_diff))
        .route("/projects/incoming", get(incoming::get_incoming))
        .route("/projects/draft", get(draft::get_draft_preview))
        .route("/projects/conflict", get(conflict::get_conflict))
        .route(
            "/projects/resolution/plan",
            post(resolution::plan_resolution),
        )
        .route("/projects/resolution", post(resolution::resolve_conflict))
}

async fn unknown() -> ApiError {
    ApiError::bad_request("the API has no such operation".to_string())
}

/// Runs `answer` on the blocking pool: the core and the adapters read files and git.
async fn blocking<F>(answer: F) -> Response
where
    F: FnOnce() -> Result<Response, ApiError> + Send + 'static,
{
    match tokio::task::spawn_blocking(answer).await {
        Ok(Ok(response)) => response,
        Ok(Err(refusal)) => refusal.into_response(),
        Err(_) => ApiError::failed_inside().into_response(),
    }
}

/// A `200` with `body` as JSON.
fn ok(body: impl Serialize) -> Result<Response, ApiError> {
    Ok(Json(body).into_response())
}

/// A `201` with `body` as JSON.
fn created(body: impl Serialize) -> Result<Response, ApiError> {
    Ok((StatusCode::CREATED, Json(body)).into_response())
}
