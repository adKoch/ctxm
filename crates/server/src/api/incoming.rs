//! `getIncoming`: what `ctxm update` would change, read-only. The plan is the one
//! `ctxm -C <project> update --dry-run` makes (`update::plan_update`, no values, the same project
//! built-ins), so its identifier is the one `ctxm update --yes <planId>` applies. Nothing is
//! written.

mod reviewed;

use std::collections::BTreeMap;
use std::path::Path;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;
use ctxm_core::rendering::ProjectBuiltins;
use ctxm_core::update::{plan_update, UpdateChange, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;
use serde::Serialize;

use super::diff::ProjectFiles;
use super::library::open_library;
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
    source: String,
    from_commit: String,
    to_commit: String,
    up_to_date: bool,
    plan_id: String,
    code_running_changes: usize,
    conflicted_files: usize,
    files: Vec<ReviewedFile>,
    lines: Vec<String>,
}

pub async fn get_incoming(
    State(state): State<AppState>,
    Params(query): Params<ProjectFiles>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        let history = project.history()?;
        let previous = the_template(&history)?;
        let library = open_library(&state)?;
        let update = Update::planned(&library, &project, &previous)?;
        let selection = Selection::of(&update.plan, query.file.as_deref())?;
        ok(update.incoming(&project, &history, &selection))
    })
    .await
}

/// One template per project in 0.1, as `ctxm update` refuses others.
fn the_template(history: &History) -> Result<AppliedTemplate, ApiError> {
    match history.templates.as_slice() {
        [template] => Ok(template.clone()),
        [] => Err(ApiError::new(
            axum::http::StatusCode::CONFLICT,
            "not-applied",
            "no template is applied to this project; use `ctxm apply <template>` first".into(),
        )),
        several => Err(several_templates(several)),
    }
}

fn several_templates(templates: &[AppliedTemplate]) -> ApiError {
    let names: Vec<String> = templates.iter().map(|t| escaped(&t.name)).collect();
    refusal::plan_refused(format!(
        "several templates are applied to this project ({}); an update handles one template \
         per project",
        names.join(", ")
    ))
}

/// The update's plan, from the pin the history records to the library's current commit.
struct Update {
    previous: AppliedTemplate,
    target: AppliedTemplate,
    plan: UpdatePlan,
}

impl Update {
    fn planned(
        library: &GitLibrary,
        project: &Project,
        previous: &AppliedTemplate,
    ) -> Result<Self, ApiError> {
        let target = AppliedTemplate {
            commit: library.commit(),
            ..previous.clone()
        };
        let plan = plan(library, project, &target)?;
        Ok(Self {
            previous: previous.clone(),
            target,
            plan,
        })
    }

    fn incoming(&self, project: &Project, history: &History, selection: &Selection) -> Incoming {
        let up_to_date = self.is_up_to_date(history);
        Incoming {
            project: Label::of(&project.path),
            template: Label::of(&self.target.name),
            source: self.target.source.clone(),
            from_commit: self.previous.commit.clone(),
            to_commit: self.target.commit.clone(),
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
        }
    }

    /// Nothing new: the same pin and values, and no file to write (`ctxm update` then says
    /// `up-to-date` and lists only the files still conflicted).
    fn is_up_to_date(&self, history: &History) -> bool {
        let left_alone = |change| matches!(change, UpdateChange::Unchanged | UpdateChange::Skip);
        let files = self.plan.files();
        *self.plan.history() == history.clone().sorted()
            && files.iter().all(|file| left_alone(file.change))
    }
}

/// The plan `ctxm update --dry-run` makes: no `--var` values.
fn plan(
    library: &GitLibrary,
    project: &Project,
    target: &AppliedTemplate,
) -> Result<UpdatePlan, ApiError> {
    let request = UpdateRequest {
        template: &target.name,
        source: &target.source,
        commit: &target.commit,
        values: &BTreeMap::new(),
        project: &builtins(&project.path),
    };
    let planned = plan_update(library, &project.files, &request);
    planned.map_err(|error| refusal::plan_refused(error.to_string()))
}

/// `project.name` and `project.path` as the CLI gives them after `-C <project>`: the registered
/// path is the folder the CLI was in when it registered the project.
fn builtins(path: &str) -> ProjectBuiltins {
    let name = Path::new(path).file_name().unwrap_or_default();
    ProjectBuiltins {
        name: name.to_string_lossy().into_owned(),
        path: path.to_string(),
    }
}
