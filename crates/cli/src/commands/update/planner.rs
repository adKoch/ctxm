//! Which templates an update plans, and the plan itself: every template of the project, or the
//! one named, moved to the pins the core chooses (`plan_scoped_update`, ADR-004, REQ-010 §2.6).
//! The project is always planned as one whole.

use std::collections::BTreeMap;

use ctxm_core::history::{AppliedTemplate, History, TemplateInstance};
use ctxm_core::library::Library;
use ctxm_core::update::{plan_scoped_update, ScopedUpdate, UpdateError, UpdatePlan, UpdateRequest};
use ctxm_library_git::GitLibrary;

use super::moves::{matching, Moves};
use crate::commands::apply::project_builtins;
use crate::commands::named::{at_sign_hint, planning_refused};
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
    requested: Requested,
    commit: String,
}

/// The template instance that stands for the update in the request: the one named, or the first
/// (the core chooses each template's pin), with the source the project reads it from.
struct Requested {
    instance: TemplateInstance,
    source: String,
}

impl<'a> Planner<'a> {
    /// A template named but not applied to the project is refused by the core when it plans.
    pub fn new(library: &'a GitLibrary, applied: AppliedProject, wanted: Wanted) -> Self {
        Self {
            library,
            values: wanted.values.iter().cloned().collect(),
            requested: requested(&applied.templates, &wanted.moves),
            moves: wanted.moves,
            before: applied.history.sorted(),
            commit: library.commit(),
            previous: applied.templates,
        }
    }

    /// The core moves the templates the request names to the pins it chooses.
    pub fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let empty = BTreeMap::new();
        let (project_values, instance_values) = match self.moves {
            Moves::Every => (&self.values, BTreeMap::new()),
            Moves::One { .. } => (&empty, self.values.clone()),
        };
        let scoped = ScopedUpdate {
            request: UpdateRequest {
                template: &self.requested.instance.template,
                source: &self.requested.source,
                commit: &self.commit,
                values: project_values,
                project: &builtins,
            },
            scope: self.moves.scope(),
            presets: self.requested.instance.presets.clone(),
            instance_values,
        };
        plan_scoped_update(Library::of(self.library), &project(), &scoped).map_err(refused)
    }

    /// Nothing new: the same pin and values, and no file to write (`UpdatePlan::is_up_to_date`,
    /// which the API's `getIncoming` uses too).
    pub fn up_to_date(&self, plan: &UpdatePlan) -> bool {
        plan.is_up_to_date(&self.before)
    }
}

/// The name the user gave is passed on even when the project lacks it, for the core to refuse;
/// the source is then the first template's, as the project reads one library.
fn requested(templates: &[AppliedTemplate], moves: &Moves) -> Requested {
    let first = templates
        .first()
        .expect("an applied project has a template (`applied_project`, `applied_named`)");
    let instance = match moves {
        Moves::Every => first.instance(),
        Moves::One { instance, .. } => instance.clone(),
    };
    let applied = matching(templates, &instance).unwrap_or(first);
    Requested {
        instance,
        source: applied.source.clone(),
    }
}

fn refused(error: UpdateError) -> CliError {
    match &error {
        UpdateError::NotApplied(template) => not_applied(&error, template),
        UpdateError::Ambiguous(_) => planning_refused("", &error),
        _ => CliError::Failed(error.to_string()),
    }
}

/// The core's refusal, led by why a name with `@` was read as a name.
fn not_applied(error: &UpdateError, template: &str) -> CliError {
    planning_refused(&at_sign_hint(template), error)
}
