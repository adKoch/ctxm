//! `getIncoming`: what `ctxm update` would change, read-only. The plan is the one
//! `ctxm -C <project> update --dry-run` makes (`update::plan_update` over every template of the
//! project, no values, the same project built-ins), so its identifier is the one
//! `ctxm update --yes <planId>` applies. Nothing is written.

pub mod reviewed;

use std::collections::BTreeMap;
use std::path::Path;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::Library;
use ctxm_core::rendering::ProjectBuiltins;
use ctxm_core::update::{plan_update, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;
use serde::Serialize;

use super::clashes::Clashes;
use super::diff::ProjectFiles;
use super::library::open_library;
use super::presets::TemplateInstanceAnswer;
use super::project::Project;
use super::request::Params;
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;
use reviewed::{diff_lines, ReviewedFile, Selection};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Incoming {
    project: Label,
    template: Label,
    templates: Vec<Label>,
    instances: Vec<TemplateInstanceAnswer>,
    source: String,
    from_commit: String,
    to_commit: String,
    up_to_date: bool,
    plan_id: String,
    code_running_changes: usize,
    conflicted_files: usize,
    files: Vec<ReviewedFile>,
    lines: Vec<String>,
    clashes: Clashes,
}

pub async fn get_incoming(
    State(state): State<AppState>,
    Params(query): Params<ProjectFiles>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        let history = project.history()?;
        let previous = the_templates(&history)?;
        let library = open_library(&state)?;
        let update = Update::planned(&library, &project, previous)?;
        let selection = Selection::of(&update.plan, query.file.as_deref())?;
        ok(update.incoming(&project, &history, &selection))
    })
    .await
}

/// The project's templates in the order they were added, never none: they are planned as one
/// whole, each to its own pin, as `ctxm update` plans them (REQ-009 §2a.4, REQ-010 §2.6).
fn the_templates(history: &History) -> Result<Vec<AppliedTemplate>, ApiError> {
    if history.templates.is_empty() {
        return Err(not_applied());
    }
    Ok(history.templates.clone())
}

fn not_applied() -> ApiError {
    ApiError::new(
        axum::http::StatusCode::CONFLICT,
        "not-applied",
        "no template is applied to this project; use `ctxm apply <template>` first".into(),
    )
}

/// The update's plan, from the pins the history records to the pins the plan records. The
/// first template stands for the project's templates in the request and in the answer's
/// `template`, as in `ctxm update`'s `plan` record.
struct Update {
    previous: Vec<AppliedTemplate>,
    target: Vec<AppliedTemplate>,
    plan: UpdatePlan,
}

impl Update {
    fn planned(
        library: &GitLibrary,
        project: &Project,
        previous: Vec<AppliedTemplate>,
    ) -> Result<Self, ApiError> {
        let plan = plan(library, project, &previous[0])?;
        let target = plan.history().templates.clone();
        Ok(Self {
            previous,
            target,
            plan,
        })
    }

    // One literal of the reply's fields reads better whole than split (clean-code rule 22).
    fn incoming(&self, project: &Project, history: &History, selection: &Selection) -> Incoming {
        let up_to_date = self.plan.is_up_to_date(history);
        let (previous, first) = (&self.previous[0], &self.target[0]);
        Incoming {
            project: Label::of(&project.path),
            template: Label::of(&first.label()),
            templates: self.target.iter().map(|t| Label::of(&t.label())).collect(),
            instances: self
                .target
                .iter()
                .map(TemplateInstanceAnswer::of_applied)
                .collect(),
            source: first.source.clone(),
            from_commit: previous.pin.commit().to_string(),
            to_commit: first.pin.commit().to_string(),
            up_to_date,
            plan_id: self.plan.id().to_string(),
            code_running_changes: self.plan.code_running_changes(),
            conflicted_files: self.plan.conflicted_files(),
            files: if up_to_date {
                selection.still_conflicted()
            } else {
                selection.reviewed()
            },
            lines: diff_lines(selection.files()),
            clashes: Clashes::of(self.plan.clashes()),
        }
    }
}

/// The plan `ctxm update --dry-run` makes: no `--var` values, and the project built-ins the CLI
/// gives after `-C <project>` (the registered path is the folder the CLI was in when it
/// registered the project).
fn plan(
    library: &GitLibrary,
    project: &Project,
    first: &AppliedTemplate,
) -> Result<UpdatePlan, ApiError> {
    let builtins = ProjectBuiltins::of_folder(Path::new(&project.path));
    let request = UpdateRequest {
        template: &first.name,
        source: &first.source,
        commit: &library.commit(),
        values: &BTreeMap::new(),
        project: &builtins,
    };
    let planned = plan_update(Library::of(library), &project.files, &request);
    planned.map_err(refusal::update)
}
