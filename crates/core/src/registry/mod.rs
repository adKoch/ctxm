//! The registry: which projects on this machine use which template, so `ctxm update --all
//! <template>` can reach them (ADR-004 decision 7). It holds absolute project paths per template
//! and nothing else: each project's history stays in its own `.ctxm/`. Pure: an adapter reads and
//! writes the file, which is kept with the user's ctxm data, outside the library.
//!
//! ```toml
//! version = 1
//!
//! [templates]
//! rust = ["/home/me/api", "/home/me/cli"]
//! ```

mod error;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

pub use error::RegistryError;

use crate::library::{escaped, escaped_keeping_lines};

/// The version written and the only one read.
const FORMAT_VERSION: u32 = 1;

/// Project paths per template name, each path once, both sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    templates: BTreeMap<String, BTreeSet<String>>,
}

impl Registry {
    /// Records that the project at the absolute path `project` uses `template`; recording it
    /// again changes nothing.
    pub fn register(&mut self, template: &str, project: &str) {
        let projects = self.templates.entry(template.to_string()).or_default();
        projects.insert(project.to_string());
    }

    /// Records that the project no longer uses `template` (an unapply took it out); a template
    /// left without projects is no longer listed. Unregistering a project not listed changes
    /// nothing.
    pub fn unregister(&mut self, template: &str, project: &str) {
        let Some(projects) = self.templates.get_mut(template) else {
            return;
        };
        projects.remove(project);
        if projects.is_empty() {
            self.templates.remove(template);
        }
    }

    pub fn contains(&self, template: &str, project: &str) -> bool {
        self.templates
            .get(template)
            .is_some_and(|projects| projects.contains(project))
    }

    /// The projects registered for `template`, sorted by path; none for a template never applied.
    pub fn projects(&self, template: &str) -> Vec<&str> {
        let projects = self.templates.get(template).into_iter().flatten();
        projects.map(String::as_str).collect()
    }

    /// Every registered project, each path once with the templates it is registered for, in
    /// path order (templates in name order); none for an empty registry.
    pub fn every_project(&self) -> Vec<RegisteredProject<'_>> {
        let mut projects: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (template, paths) in &self.templates {
            for path in paths {
                projects.entry(path).or_default().push(template);
            }
        }
        projects
            .into_iter()
            .map(|(path, templates)| RegisteredProject { path, templates })
            .collect()
    }
}

/// One project of the registry: its absolute path and the templates registered for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredProject<'a> {
    pub path: &'a str,
    /// In name order; never empty.
    pub templates: Vec<&'a str>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryFile {
    version: u32,
    #[serde(default)]
    templates: BTreeMap<String, BTreeSet<String>>,
}

/// The registry's file text, in a stable order.
pub fn render_registry(registry: &Registry) -> String {
    let file = RegistryFile {
        version: FORMAT_VERSION,
        templates: registry.templates.clone(),
    };
    toml::to_string(&file).expect("a map of strings always renders as TOML")
}

/// The registry in a file text. Nothing is guessed: another version, an unknown key or a
/// relative path is an error.
pub fn parse_registry(text: &str) -> Result<Registry, RegistryError> {
    check_version(text)?;
    let file: RegistryFile = toml::from_str(text).map_err(|error| unreadable(text, &error))?;
    check_absolute(&file.templates)?;
    Ok(Registry {
        templates: file.templates,
    })
}

/// Read first and leniently, so a newer format is reported as a newer version.
fn check_version(text: &str) -> Result<(), RegistryError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let found: VersionOnly = toml::from_str(text).map_err(|error| unreadable(text, &error))?;
    if found.version == FORMAT_VERSION {
        return Ok(());
    }
    Err(RegistryError::UnsupportedVersion(found.version))
}

fn check_absolute(templates: &BTreeMap<String, BTreeSet<String>>) -> Result<(), RegistryError> {
    let mut paths = templates.values().flatten();
    match paths.find(|path| !Path::new(path).is_absolute()) {
        None => Ok(()),
        Some(relative) => Err(RegistryError::Unreadable(format!(
            "the project path \"{}\" is not absolute",
            escaped(relative)
        ))),
    }
}

/// The parser quotes what it finds, so the message is escaped like every text from outside.
fn unreadable(text: &str, error: &toml::de::Error) -> RegistryError {
    let line = error
        .span()
        .map(|span| text[..span.start].matches('\n').count() + 1);
    let message = match line {
        Some(line) => format!("line {line}: {}", error.message()),
        None => error.message().to_string(),
    };
    RegistryError::Unreadable(escaped_keeping_lines(&message))
}

#[cfg(test)]
mod tests;
