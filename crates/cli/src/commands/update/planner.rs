//! Which templates an update plans, and the plan itself: every template of the project, moved
//! together to the pins the core chooses (`plan_update`, ADR-004, REQ-010 §2.6).

use std::collections::BTreeMap;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::Library;
use ctxm_core::update::{plan_scoped_update, ScopedUpdate, UpdateError, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;

use super::moves::{named, Moves};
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

/// What the user asked to update: the templates it moves and the values it sets.
pub struct Wanted<'a> {
    pub moves: Moves,
    pub values: &'a [(String, String)],
}

/// Plans the update of the templates `moves` names, each to the pin the core chooses for it, the
/// library opened at its current commit.
pub struct Planner<'a> {
    library: &'a GitLibrary,
    values: BTreeMap<String, String>,
    pub moves: Moves,
    /// The history before the update, in the lock's order.
    before: History,
    /// The templates with the pin the history records now.
    pub previous: Vec<AppliedTemplate>,
    /// The template that stands for the update in the request: the one named, or the first (the
    /// core chooses each template's pin).
    requested: AppliedTemplate,
    commit: String,
}

impl<'a> Planner<'a> {
    /// A template named but not applied to the project is refused here, before the library is
    /// read.
    pub fn new(
        library: &'a GitLibrary,
        applied: AppliedProject,
        wanted: Wanted,
    ) -> Result<Self, CliError> {
        let requested = requested_template(&applied.templates, &wanted.moves)?;
        Ok(Self {
            library,
            values: wanted.values.iter().cloned().collect(),
            moves: wanted.moves,
            before: applied.history.sorted(),
            requested,
            commit: library.commit(),
            previous: applied.templates,
        })
    }

    /// The core moves the templates the request names to the pins it chooses.
    pub fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let scoped = ScopedUpdate {
            request: UpdateRequest {
                template: &self.requested.name,
                source: &self.requested.source,
                commit: &self.commit,
                values: &self.values,
                project: &builtins,
            },
            scope: self.moves.scope(),
        };
        plan_scoped_update(Library::of(self.library), &project(), &scoped).map_err(refused)
    }

    /// Nothing new: the same pin and values, and no file to write (`UpdatePlan::is_up_to_date`,
    /// which the API's `getIncoming` uses too).
    pub fn up_to_date(&self, plan: &UpdatePlan) -> bool {
        plan.is_up_to_date(&self.before)
    }
}

fn requested_template(
    templates: &[AppliedTemplate],
    moves: &Moves,
) -> Result<AppliedTemplate, CliError> {
    match moves {
        Moves::Every => Ok(templates[0].clone()),
        Moves::One { template, .. } => named(templates, template)
            .cloned()
            .ok_or_else(|| not_applied(template)),
    }
}

fn not_applied(template: &str) -> CliError {
    let refusal = UpdateError::NotApplied(template.to_string()).to_string();
    CliError::Failed(format!(
        "{refusal}{}; nothing was written",
        at_sign_hint(template)
    ))
}

/// Why `team@x` is read as a name: only what follows the last `@`, when it is a version, is one.
fn at_sign_hint(template: &str) -> &'static str {
    if template.contains('@') {
        "; a name is read with a version only when what follows its last `@` is a version"
    } else {
        ""
    }
}

fn refused(error: UpdateError) -> CliError {
    CliError::Failed(error.to_string())
}
