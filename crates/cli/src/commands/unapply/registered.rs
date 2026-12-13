//! The registry after an unapply: the project leaves the list of every template the plan takes
//! out of its history (whole, or with its last file, whatever the request), so `update --all`
//! no longer reaches it under that template.

use ctxm_core::history::History;

use crate::environment::Environment;
use crate::error::CliError;
use crate::registry::{Registration, RegistryFile};

/// The templates whose registry entry for the project goes once the plan is written.
pub struct Unregistration {
    templates: Vec<String>,
}

impl Unregistration {
    /// The templates `before` lists and `after` no longer does. When there are any, the
    /// registry is read before the question, so one that cannot be read refuses the unapply
    /// with nothing written, as it refuses an apply.
    pub fn prepare(
        before: &History,
        after: Option<&History>,
        environment: &Environment,
    ) -> Result<Self, CliError> {
        let templates = gone(before, after);
        if !templates.is_empty() {
            RegistryFile::locate(environment)?.load()?;
        }
        Ok(Self { templates })
    }

    /// Takes the project out under each template; the files are written by now.
    pub fn remove(self, environment: &Environment) -> Result<(), CliError> {
        let remove = |template: &String| Registration::prepare(template, environment)?.remove();
        self.templates.iter().try_for_each(remove)
    }
}

fn gone(before: &History, after: Option<&History>) -> Vec<String> {
    let listed =
        |name: &str| after.is_some_and(|history| history.templates.iter().any(|t| t.name == name));
    let mut removed = Vec::new();
    for template in &before.templates {
        if !listed(&template.name) && !removed.contains(&template.name) {
            removed.push(template.name.clone());
        }
    }
    removed
}
