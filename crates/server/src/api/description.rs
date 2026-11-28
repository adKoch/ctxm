//! `setTemplateDescription`: a local template's description replaced as one library commit
//! (`LibraryWriter::store_description`, REQ-003 §2.3). Refused, with nothing written, for a name
//! the library could not store (`400 invalid-name`, as compose answers), when the library moved on
//! since the page read it at `readAt`, for a name that is no local template, and when the user
//! has changes of the `template.toml` that are not committed.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::LibraryWriter;
use serde::{Deserialize, Serialize};

use super::library::open_library;
use super::request::{Body, NoParameters, Params};
use super::template::check_name;
use super::text::Label;
use super::{blocking, ok, refusal};
use crate::state::AppState;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Request {
    name: String,
    read_at: String,
    description: String,
}

#[derive(Serialize)]
struct Described {
    template: Label,
    commit: String,
    description: Label,
}

pub async fn set_template_description(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(request): Body<Request>,
) -> Response {
    blocking(move || {
        check_name(&request.name)?;
        let _writing = state.writing();
        let library = open_library(&state)?;
        let commit = library
            .store_description(&request.name, &request.read_at, &request.description)
            .map_err(refusal::writing)?;
        ok(Described {
            template: Label::of(&request.name),
            commit,
            description: Label::of(&request.description),
        })
    })
    .await
}
