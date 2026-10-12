//! Which template an update plans, and the plan itself: the project's one applied template, at
//! the library's current commit (`plan_update`, ADR-004).

use std::collections::BTreeMap;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;
use ctxm_core::update::{plan_update, UpdateChange, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;

use crate::commands::apply::project_builtins;
use crate::commands::status::{managed_history, project};
use crate::error::CliError;

/// The project's history before the update and the template it records.
pub struct AppliedProject {
    pub history: History,
    pub template: AppliedTemplate,
}

/// The project's history and its one applied template (one template per project in 0.1). A
/// project without a history is refused before the library is opened.
pub fn applied_project() -> Result<AppliedProject, CliError> {
    let history = managed_history(&project())?;
    let template = the_template(&history)?;
    Ok(AppliedProject { history, template })
}

/// The project's history if it names `template`, as `update --all` reaches a registered project;
/// `None` when it names another template or none. Several are refused as `ctxm update` refuses
/// them.
pub fn applied_named(history: History, template: &str) -> Result<Option<AppliedProject>, CliError> {
    if !history
        .templates
        .iter()
        .any(|applied| applied.name == template)
    {
        return Ok(None);
    }
    let template = the_template(&history)?;
    Ok(Some(AppliedProject { history, template }))
}

fn the_template(history: &History) -> Result<AppliedTemplate, CliError> {
    match history.templates.as_slice() {
        [template] => Ok(template.clone()),
        [] => Err(CliError::Failed(
            "no template is applied to this project; use `ctxm apply <template>` first; nothing \
             was written"
                .to_string(),
        )),
        several => Err(several_templates(several)),
    }
}

fn several_templates(templates: &[AppliedTemplate]) -> CliError {
    let names: Vec<String> = templates.iter().map(|t| escaped(&t.name)).collect();
    CliError::Failed(format!(
        "several templates are applied to this project ({}); an update handles one template per \
         project; nothing was written",
        names.join(", ")
    ))
}

/// Plans the update of the project's template to the library's current commit.
pub struct Planner<'a> {
    library: &'a GitLibrary,
    values: BTreeMap<String, String>,
    /// The history before the update, in the lock's order.
    before: History,
    /// The template with the pin the history records now.
    pub previous: AppliedTemplate,
    /// The template with the pin the library was opened at: what the history will record.
    pub target: AppliedTemplate,
}

impl<'a> Planner<'a> {
    pub fn new(
        library: &'a GitLibrary,
        applied: AppliedProject,
        values: &[(String, String)],
    ) -> Self {
        let target = AppliedTemplate {
            commit: library.commit(),
            ..applied.template.clone()
        };
        Self {
            library,
            values: values.iter().cloned().collect(),
            before: applied.history.sorted(),
            previous: applied.template,
            target,
        }
    }

    pub fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let request = UpdateRequest {
            template: &self.target.name,
            source: &self.target.source,
            commit: &self.target.commit,
            values: &self.values,
            project: &builtins,
        };
        plan_update(self.library, &project(), &request)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    /// Nothing new: the same pin and values, and no file to write, so writing would change
    /// nothing.
    pub fn up_to_date(&self, plan: &UpdatePlan) -> bool {
        let left_alone = |change| matches!(change, UpdateChange::Unchanged | UpdateChange::Skip);
        *plan.history() == self.before && plan.files().iter().all(|f| left_alone(f.change))
    }
}

/// `--yes` runs only the plan a dry run printed: anything else changed, so it is refused.
pub fn check_same_plan(plan: &UpdatePlan, identifier: &str) -> Result<(), CliError> {
    if plan.id() == identifier {
        return Ok(());
    }
    Err(CliError::Failed(format!(
        "the plan is not the one `--yes {}` names: the library, the project's files or the values \
         changed since the dry run; nothing was written. Run `ctxm update --dry-run` again to \
         review it",
        escaped(identifier)
    )))
}
