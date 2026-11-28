//! `createTemplate` and `saveTemplate`: a template written in the template editor, new or an
//! edit of a local one, planned by the core (`plan_new_template`, `plan_template_edit`) and
//! stored as one library commit (`LibraryWriter::store_template`; REQ-004, ADR-019). Refused,
//! with nothing written: a malformed body, a malformed name, content for a denylisted path, a
//! library that moved on since `readAt`, whatever the core's plan refuses, and uncommitted user
//! work on a path the save would write. No project file is touched. `checkTemplate` (`check`)
//! takes the same steps up to the plan and stores nothing.

mod check;
mod entry;
mod request;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    plan_new_template, plan_template_edit, AuthorError, AuthorKind, AuthorPlan, AuthorRequest,
    Library, LibraryWriter, WriteError,
};
use ctxm_library_git::GitLibrary;
use serde::Serialize;

pub use check::check_template;
pub use entry::{Entries, PlacedEntry, Placement};
use request::{check_denied, AuthorBody, Authoring};

use super::library::open_library;
use super::request::{Body, NoParameters, Params};
use super::template::check_name;
use super::text::Label;
use super::{blocking, created, ok, refusal, ApiError};
use crate::state::AppState;

/// What was stored: the entries as the plan stored them with their code marks, and the fragment
/// files written and removed (paths below `local/fragments/`). A check answers what the save
/// would store, at the commit it checked.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Authored {
    template: Label,
    commit: String,
    change: &'static str,
    entries: Vec<StoredEntry>,
    code_running_entries: usize,
    written: Vec<Label>,
    removed: Vec<Label>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum StoredEntry {
    Link { template: Label },
    Fragment(Placement),
}

/// The core's planner for a new template or for an edit.
type Planner = fn(Library<'_>, &AuthorRequest) -> Result<AuthorPlan, AuthorError>;

pub async fn create_template(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(body): Body<AuthorBody>,
) -> Response {
    blocking(move || {
        let (plan, commit) = author(&state, body, plan_new_template)?;
        created(authored(&plan, commit)?)
    })
    .await
}

pub async fn save_template(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(body): Body<AuthorBody>,
) -> Response {
    blocking(move || {
        let (plan, commit) = author(&state, body, plan_template_edit)?;
        ok(authored(&plan, commit)?)
    })
    .await
}

/// Checks the request, then plans and stores it under the write lock; the commit is the new one.
fn author(
    state: &AppState,
    body: AuthorBody,
    planner: Planner,
) -> Result<(AuthorPlan, String), ApiError> {
    let authoring = checked(body)?;
    let _writing = state.writing();
    let (library, plan) = plan(state, &authoring, planner)?;
    let commit = library
        .store_template(&plan, &authoring.read_at)
        .map_err(refusal::writing)?;
    Ok((plan, commit))
}

/// The checks that read no library: the body, the name and the denylist.
fn checked(body: AuthorBody) -> Result<Authoring, ApiError> {
    let authoring = body.authoring()?;
    check_name(&authoring.request.name)?;
    check_denied(&authoring.request)?;
    Ok(authoring)
}

/// The library at its current commit, refused when it moved on since `readAt`, and the core's
/// plan of the request over it.
fn plan(
    state: &AppState,
    authoring: &Authoring,
    planner: Planner,
) -> Result<(GitLibrary, AuthorPlan), ApiError> {
    let library = open_library(state)?;
    check_fresh(&library, &authoring.read_at)?;
    let plan = planner(Library::of(&library), &authoring.request).map_err(refusal::authoring)?;
    Ok((library, plan))
}

/// A plan made over a library that moved on since the page read it could refuse for a reason the
/// page never saw (the template taken, a kept fragment gone), so staleness is answered first.
fn check_fresh(library: &GitLibrary, read_at: &str) -> Result<(), ApiError> {
    let current = library.commit();
    if current == read_at {
        return Ok(());
    }
    let read_at = read_at.to_string();
    Err(refusal::writing(WriteError::Stale { read_at, current }))
}

fn authored(plan: &AuthorPlan, commit: String) -> Result<Authored, ApiError> {
    let entries = Entries {
        template: &plan.template,
    };
    let stored = entries.all(&plan.entries)?.into_iter().map(stored_entry);
    Ok(Authored {
        template: Label::of(&plan.template),
        commit,
        change: change(plan),
        entries: stored.collect(),
        code_running_entries: plan.code_running_entries(),
        written: plan
            .writes
            .iter()
            .map(|file| Label::of(&file.path))
            .collect(),
        removed: Label::all(&plan.removals),
    })
}

fn stored_entry(entry: PlacedEntry) -> StoredEntry {
    match entry {
        PlacedEntry::Link(template) => StoredEntry::Link { template },
        PlacedEntry::Fragment(placement) => StoredEntry::Fragment(placement),
    }
}

/// `unchanged`: the edit gave back the template as it was, and nothing was written.
fn change(plan: &AuthorPlan) -> &'static str {
    match plan.kind {
        AuthorKind::New => "created",
        AuthorKind::Edit if plan.changes_nothing() => "unchanged",
        AuthorKind::Edit => "changed",
    }
}
