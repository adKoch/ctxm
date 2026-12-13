//! The registry after applying the draft: the project is listed under each template of its new
//! setup and leaves the list of each template the draft took out, so `update --all` reaches it
//! under exactly its templates (REQ-009 §2a.5).

use ctxm_core::draft::DraftPlan;
use ctxm_core::history::{load_history, History};

use crate::commands::status::{broken_history, project};
use crate::environment::Environment;
use crate::error::CliError;
use crate::output::Output;
use crate::registry::{Registration, RegistryFile};

/// The templates the project is registered under, and those it leaves, once the plan is written.
pub struct Registered {
    kept: Vec<String>,
    gone: Vec<String>,
}

impl Registered {
    /// Reads the registry before the question, so one that cannot be read refuses the apply with
    /// nothing written, as it refuses every apply.
    pub fn prepare(plan: &DraftPlan, environment: &Environment) -> Result<Self, CliError> {
        RegistryFile::locate(environment)?.load()?;
        let before = load_history(&project()).map_err(broken_history)?;
        let after = plan.plan().history();
        Ok(Self {
            kept: names(after),
            gone: gone(&before.unwrap_or_default(), after),
        })
    }

    /// Lists and unlists the project, template by template; the files are written by now. Each
    /// step reads the registry again, so none undoes another.
    pub fn record(self, environment: &Environment, output: &Output) -> Result<(), CliError> {
        let registration = |template: &String| Registration::prepare(template, environment);
        for template in &self.kept {
            registration(template)?.record(output)?;
        }
        self.gone
            .iter()
            .try_for_each(|template| registration(template)?.remove())
    }
}

fn names(history: &History) -> Vec<String> {
    let mut unique = Vec::new();
    for template in &history.templates {
        if !unique.contains(&template.name) {
            unique.push(template.name.clone());
        }
    }
    unique
}

/// The templates `before` lists and `after` no longer does.
fn gone(before: &History, after: &History) -> Vec<String> {
    let kept = names(after);
    let listed_before = names(before).into_iter();
    listed_before.filter(|name| !kept.contains(name)).collect()
}
