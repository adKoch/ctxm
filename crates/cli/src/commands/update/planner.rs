//! Which templates an update plans, and the plan itself: every template of the project, moved
//! together to the pins the core chooses (`plan_update`, ADR-004, REQ-010 §2.6).

use std::collections::BTreeMap;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::Library;
use ctxm_core::update::{plan_update, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;

use crate::commands::apply::project_builtins;
use crate::commands::status::{managed_history, project};
use crate::error::CliError;

/// The project's history before the update and the templates it records, never none.
pub struct AppliedProject {
    pub history: History,
    pub templates: Vec<AppliedTemplate>,
}

/// The project's history and its applied templates, in the order they were added. A project
/// without a history, or with no template, is refused before the library is opened.
pub fn applied_project() -> Result<AppliedProject, CliError> {
    let history = managed_history(&project())?;
    if history.templates.is_empty() {
        return Err(no_template());
    }
    let templates = history.templates.clone();
    Ok(AppliedProject { history, templates })
}

fn no_template() -> CliError {
    CliError::Failed(
        "no template is applied to this project; use `ctxm apply <template>` first; nothing was \
         written"
            .to_string(),
    )
}

/// The project's history if it names `template`, as `update --all` reaches a registered project;
/// `None` when it names another template or none. A project with several templates, this one
/// among them, is updated with all of them, as `ctxm update` in it would (REQ-009 §2a.4).
pub fn applied_named(history: History, template: &str) -> Option<AppliedProject> {
    if !history
        .templates
        .iter()
        .any(|applied| applied.name == template)
    {
        return None;
    }
    let templates = history.templates.clone();
    Some(AppliedProject { history, templates })
}

/// Plans the update of the project's templates to the library's current commit.
pub struct Planner<'a> {
    library: &'a GitLibrary,
    values: BTreeMap<String, String>,
    /// The history before the update, in the lock's order.
    before: History,
    /// The templates with the pin the history records now.
    pub previous: Vec<AppliedTemplate>,
    /// The first template and the library's current commit: what stands for the project's
    /// templates in the request (the core chooses each template's pin).
    first: AppliedTemplate,
    commit: String,
}

impl<'a> Planner<'a> {
    pub fn new(
        library: &'a GitLibrary,
        applied: AppliedProject,
        values: &[(String, String)],
    ) -> Self {
        Self {
            library,
            values: values.iter().cloned().collect(),
            before: applied.history.sorted(),
            first: applied.templates[0].clone(),
            commit: library.commit(),
            previous: applied.templates,
        }
    }

    /// The core moves every template of the project to the pin it chooses; the first template
    /// stands for the project's templates in the request.
    pub fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let request = UpdateRequest {
            template: &self.first.name,
            source: &self.first.source,
            commit: &self.commit,
            values: &self.values,
            project: &builtins,
        };
        plan_update(Library::of(self.library), &project(), &request)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    /// The templates with the pins the plan records: what the history will say, which the
    /// review shows.
    pub fn target<'p>(&self, plan: &'p UpdatePlan) -> &'p [AppliedTemplate] {
        &plan.history().templates
    }

    /// Nothing new: the same pin and values, and no file to write (`UpdatePlan::is_up_to_date`,
    /// which the API's `getIncoming` uses too).
    pub fn up_to_date(&self, plan: &UpdatePlan) -> bool {
        plan.is_up_to_date(&self.before)
    }
}
