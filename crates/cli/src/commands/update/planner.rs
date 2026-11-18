//! Which templates an update plans, and the plan itself: every template of the project, moved
//! together to the library's current commit (`plan_update`, ADR-004, REQ-009 §2a.4).

use std::collections::BTreeMap;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::update::{plan_update, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;

use super::review::names;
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
/// `None` when it names another template or none. `update --all` still handles one template
/// per project (TSK-166), so several are refused.
pub fn applied_named(history: History, template: &str) -> Result<Option<AppliedProject>, CliError> {
    match history.templates.as_slice() {
        [one] if one.name == template => {}
        several if several.iter().any(|applied| applied.name == template) => {
            return Err(several_templates(several));
        }
        _ => return Ok(None),
    }
    let templates = history.templates.clone();
    Ok(Some(AppliedProject { history, templates }))
}

fn several_templates(templates: &[AppliedTemplate]) -> CliError {
    CliError::Failed(format!(
        "several templates are applied to this project ({}); `ctxm update --all` handles one \
         template per project; nothing was written. Run `ctxm update` in the project",
        names(templates)
    ))
}

/// Plans the update of the project's templates to the library's current commit.
pub struct Planner<'a> {
    library: &'a GitLibrary,
    values: BTreeMap<String, String>,
    /// The history before the update, in the lock's order.
    before: History,
    /// The templates with the pin the history records now.
    pub previous: Vec<AppliedTemplate>,
    /// The templates with the pin the library was opened at: what the history will record.
    pub target: Vec<AppliedTemplate>,
}

impl<'a> Planner<'a> {
    pub fn new(
        library: &'a GitLibrary,
        applied: AppliedProject,
        values: &[(String, String)],
    ) -> Self {
        let commit = library.commit();
        let target = applied.templates.iter().map(|template| AppliedTemplate {
            commit: commit.clone(),
            ..template.clone()
        });
        Self {
            library,
            values: values.iter().cloned().collect(),
            before: applied.history.sorted(),
            target: target.collect(),
            previous: applied.templates,
        }
    }

    /// The core moves every template of the project to the request's pin; the first template
    /// stands for the project's templates in the request.
    pub fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let first = &self.target[0];
        let request = UpdateRequest {
            template: &first.name,
            source: &first.source,
            commit: &first.commit,
            values: &self.values,
            project: &builtins,
        };
        plan_update(self.library, &project(), &request)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    /// Nothing new: the same pin and values, and no file to write (`UpdatePlan::is_up_to_date`,
    /// which the API's `getIncoming` uses too).
    pub fn up_to_date(&self, plan: &UpdatePlan) -> bool {
        plan.is_up_to_date(&self.before)
    }
}
