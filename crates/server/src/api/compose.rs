//! `composeTemplate`: a new template that follows some sources (joined by link) and copies the
//! others (joined by copy), in the order given (`library::compose`, ADR-017), stored as one
//! library commit by `LibraryWriter::store_copy`. Nothing is stored after a refusal, a clash
//! between a copied and a followed source included; no project file is touched.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    compose, ComposeRequest, ComposeSource, CopyPlan, Library, LibraryWriter, Manifest,
};
use serde::{Deserialize, Serialize};

use super::library::open_library;
use super::request::{Body, NoParameters, Params};
use super::text::Label;
use super::{blocking, created, refusal, ApiError};
use crate::state::AppState;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    name: String,
    sources: Vec<Source>,
    #[serde(default)]
    description: Option<String>,
}

/// `follow`: joined by link (it follows the source's changes); otherwise copied.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    template: String,
    follow: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Composed {
    template: Label,
    commit: String,
    description: Option<Label>,
    sources: Vec<StoredSource>,
    forked_from: Vec<Label>,
}

#[derive(Serialize)]
struct StoredSource {
    template: Label,
    follow: bool,
}

pub async fn compose_template(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(request): Body<Request>,
) -> Response {
    blocking(move || {
        let _writing = state.writing();
        let library = open_library(&state)?;
        let request = core_request(request, library.commit());
        let plan = compose(Library::of(&library), &request).map_err(refusal::compose)?;
        let commit = library.store_copy(&plan).map_err(refusal::writing)?;
        created(stored(&plan, &request, commit)?)
    })
    .await
}

fn core_request(request: Request, commit: String) -> ComposeRequest {
    let sources = request.sources.into_iter().map(|source| ComposeSource {
        template: source.template,
        follow: source.follow,
    });
    ComposeRequest {
        name: request.name,
        sources: sources.collect(),
        commit,
        description: request.description,
    }
}

/// What was stored, read back from the plan's `template.toml` rather than made again here.
fn stored(plan: &CopyPlan, request: &ComposeRequest, commit: String) -> Result<Composed, ApiError> {
    let manifest = Manifest::parse(&plan.template, &plan.manifest).map_err(refusal::library)?;
    let sources = request.sources.iter().map(|source| StoredSource {
        template: Label::of(&source.template),
        follow: source.follow,
    });
    Ok(Composed {
        template: Label::of(&plan.template),
        commit,
        description: manifest.description.as_deref().map(Label::of),
        sources: sources.collect(),
        forked_from: Label::all(&manifest.forked_from),
    })
}
