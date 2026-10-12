//! What an apply records once its files are written: the project, by its absolute path, under
//! its template, so `ctxm update --all <template>` reaches it; and what an unapply that took the
//! template out removes.

use std::io::Write;

use ctxm_core::library::escaped;
use ctxm_core::registry::Registry;

use super::RegistryFile;
use crate::environment::Environment;
use crate::error::{shown, CliError};

pub struct Registration {
    file: RegistryFile,
    registry: Registry,
    template: String,
    /// The current directory (after `-C`); `None` when it is not UTF-8 text, which the registry
    /// cannot hold.
    project: Option<String>,
}

impl Registration {
    /// Reads the registry before the apply (or unapply) writes anything, so a registry that
    /// cannot be read refuses it with nothing written.
    pub fn prepare(template: &str, environment: &Environment) -> Result<Self, CliError> {
        let file = RegistryFile::locate(environment)?;
        let registry = file.load()?;
        let folder = std::env::current_dir().map_err(|error| {
            CliError::Failed(format!("cannot find the project folder: {error}"))
        })?;
        Ok(Self {
            file,
            registry,
            template: template.to_string(),
            project: folder.to_str().map(str::to_string),
        })
    }

    /// Adds the project, unless it is listed already; the apply has written its files by now.
    pub fn record(mut self) -> Result<(), CliError> {
        let Some(project) = self.project.take() else {
            say_not_registered();
            return Ok(());
        };
        if self.registry.contains(&self.template, &project) {
            return Ok(());
        }
        self.registry.register(&self.template, &project);
        self.file
            .save(&self.registry)
            .map_err(|error| not_registered(&self.template, &error))
    }

    /// Takes the project out, if it is listed; an unapply took the template out of its history
    /// by now. A path that is not UTF-8 was never registered.
    pub fn remove(mut self) -> Result<(), CliError> {
        let Some(project) = self.project.take() else {
            return Ok(());
        };
        if !self.registry.contains(&self.template, &project) {
            return Ok(());
        }
        self.registry.unregister(&self.template, &project);
        self.file
            .save(&self.registry)
            .map_err(|error| not_unregistered(&self.template, &error))
    }
}

/// A note for people on stderr; nobody can act on a failure to print it.
fn say_not_registered() {
    let _ = writeln!(
        std::io::stderr(),
        "note: the project's path is not UTF-8 text, so it is not registered: `ctxm update --all` \
         will not reach it"
    );
}

fn not_registered(template: &str, error: &CliError) -> CliError {
    CliError::Failed(format!(
        "template {} was applied to {}, but the project could not be registered, so `ctxm \
         update --all` will not reach it: {error}",
        escaped(template),
        project_folder()
    ))
}

/// `update --all` then flags the project `not-managed` instead of updating it.
fn not_unregistered(template: &str, error: &CliError) -> CliError {
    CliError::Failed(format!(
        "template {} was unapplied from {}, but the project could not be taken out of the \
         registry, so `ctxm update --all` still lists it: {error}",
        escaped(template),
        project_folder()
    ))
}

fn project_folder() -> String {
    std::env::current_dir().map_or_else(|_| "the project".to_string(), |at| shown(&at))
}
