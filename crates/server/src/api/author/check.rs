//! `checkTemplate`: a draft of the template editor planned as its save would plan it, nothing
//! stored, so the page shows each entry's code marks, or the save's refusal, before the save
//! (REQ-004 §4, ADR-019 §4). One marking rule, the core's plan.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{plan_new_template, plan_template_edit};
use serde::Deserialize;

use super::super::request::{Body, Params};
use super::super::{blocking, ok};
use super::request::AuthorBody;
use super::{authored, checked, plan, Planner};
use crate::state::AppState;

/// Which save the draft is checked for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckedSave {
    save: SaveKind,
}

/// `new` as `createTemplate` plans it, `edit` as `saveTemplate` does.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum SaveKind {
    New,
    Edit,
}

/// Takes the save's steps up to its plan and answers what the save would store, with the commit
/// checked. No write lock: the library is read at one pinned commit, and nothing is written.
pub async fn check_template(
    State(state): State<AppState>,
    Params(query): Params<CheckedSave>,
    Body(body): Body<AuthorBody>,
) -> Response {
    let planner: Planner = match query.save {
        SaveKind::New => plan_new_template,
        SaveKind::Edit => plan_template_edit,
    };
    blocking(move || {
        let authoring = checked(body)?;
        let (_library, plan) = plan(&state, &authoring, planner)?;
        ok(authored(&plan, authoring.read_at)?)
    })
    .await
}
