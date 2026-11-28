//! `planResolution` and `resolveConflict`: marking a conflicted file resolved, with the content
//! the user wrote (`resolve::plan_resolve_with_content`) or as the file is on disk
//! (`plan_resolve`, what `ctxm resolve` does). The review is the CLI's: the change, the
//! `EXECUTABLE` flag, every code mark and the diff. `resolveConflict` writes only the plan whose
//! identifier the review gave, file and lock all or nothing; anything else is `plan-changed`.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use ctxm_core::apply::{ChangeKind, CodeRisk};
use ctxm_core::history::ProjectFiles;
use ctxm_core::resolve::{plan_resolve, plan_resolve_with_content, ResolvePlan};
use ctxm_core::status::ChangeSides;
use serde::{Deserialize, Serialize};

use super::error::CliExit;
use super::project::Project;
use super::request::{Body, NoParameters, Params};
use super::text::{Content, Label};
use super::{blocking, ok, refusal, ApiError};
use crate::denylist::is_denied;
use crate::state::AppState;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionRequest {
    project: String,
    file: String,
    content: Option<Content>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ResolveRequest {
    project: String,
    file: String,
    content: Option<Content>,
    plan_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolutionReview {
    path: Label,
    plan_id: String,
    change: &'static str,
    executable: bool,
    marks: Vec<&'static str>,
    code_running_changes: usize,
    lines: Vec<String>,
    conflicts_left: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Resolved {
    path: Label,
    conflicts_left: usize,
    cli: CliExit,
}

/// What both operations plan: the file of a registered project, and the content if any.
struct Resolution<'a> {
    project: &'a str,
    file: &'a str,
    content: Option<&'a Content>,
}

pub async fn plan_resolution(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(request): Body<ResolutionRequest>,
) -> Response {
    blocking(move || {
        let (_, plan) = request.resolution().planned(&state)?;
        ok(review(&plan))
    })
    .await
}

pub async fn resolve_conflict(
    State(state): State<AppState>,
    _: Params<NoParameters>,
    Body(request): Body<ResolveRequest>,
) -> Response {
    blocking(move || {
        let _writing = state.writing();
        let (mut project, plan) = request.resolution().planned(&state)?;
        check_reviewed(&plan, &request.plan_id)?;
        write(&mut project, &plan)?;
        ok(Resolved {
            path: Label::of(plan.path()),
            conflicts_left: plan.conflicts_left(),
            cli: CliExit::with_conflicts(plan.conflicts_left()),
        })
    })
    .await
}

impl ResolutionRequest {
    fn resolution(&self) -> Resolution<'_> {
        Resolution {
            project: &self.project,
            file: &self.file,
            content: self.content.as_ref(),
        }
    }
}

impl ResolveRequest {
    fn resolution(&self) -> Resolution<'_> {
        Resolution {
            project: &self.project,
            file: &self.file,
            content: self.content.as_ref(),
        }
    }
}

impl Resolution<'_> {
    /// The plan, after the registry check and, for content, the denylist: neither reads a file.
    fn planned(&self, state: &AppState) -> Result<(Project, ResolvePlan), ApiError> {
        let project = Project::registered(state, self.project)?;
        let plan = match self.content {
            Some(content) => self.with_content(&project, content)?,
            None => plan_resolve(&project.files, self.file).map_err(refusal::resolve)?,
        };
        Ok((project, plan))
    }

    fn with_content(&self, project: &Project, content: &Content) -> Result<ResolvePlan, ApiError> {
        if is_denied(self.file) {
            return Err(refusal::denied_path(self.file));
        }
        let bytes = content.bytes()?;
        plan_resolve_with_content(&project.files, self.file, &bytes).map_err(refusal::resolve)
    }
}

fn review(plan: &ResolvePlan) -> ResolutionReview {
    ResolutionReview {
        path: Label::of(plan.path()),
        plan_id: plan.id().to_string(),
        change: plan.change().name(),
        executable: plan.executable(),
        marks: written_marks(plan),
        code_running_changes: plan.code_running_changes(),
        lines: written_diff(plan),
        conflicts_left: plan.conflicts_left(),
    }
}

/// Why the written file can run code; none when only the lock changes.
fn written_marks(plan: &ResolvePlan) -> Vec<&'static str> {
    match writes(plan) {
        true => plan.risks().iter().copied().map(CodeRisk::name).collect(),
        false => Vec::new(),
    }
}

/// From the file on disk (`/dev/null` when missing) to the content; none when only the lock
/// changes.
fn written_diff(plan: &ResolvePlan) -> Vec<String> {
    let sides = ChangeSides {
        path: plan.path(),
        before: plan.before().map(|file| file.bytes.as_slice()),
        after: plan.content(),
    };
    match writes(plan) {
        true => sides.diff(),
        false => Vec::new(),
    }
}

/// Only a created or modified file is written; otherwise only the lock changes.
fn writes(plan: &ResolvePlan) -> bool {
    matches!(plan.change(), ChangeKind::Create | ChangeKind::Modify)
}

/// The file, the lock or the content changed since the review: nothing is written.
fn check_reviewed(plan: &ResolvePlan, reviewed: &str) -> Result<(), ApiError> {
    if plan.id() == reviewed {
        return Ok(());
    }
    let message = "the project changed since the review; nothing was written, review it again";
    Err(ApiError::new(
        StatusCode::CONFLICT,
        "plan-changed",
        message.into(),
    ))
}

fn write(project: &mut Project, plan: &ResolvePlan) -> Result<(), ApiError> {
    let failed = StatusCode::INTERNAL_SERVER_ERROR;
    let written = project.files.write_all(plan.write_plan());
    written.map_err(|error| ApiError::new(failed, "write-failed", error.to_string()))
}
