//! The values a fragment can read: template variables, project values and the built-ins.

use std::collections::BTreeMap;
use std::path::Path;

use minijinja::Value;

/// The built-in `project.name` and `project.path`, given by the caller (ADR-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBuiltins {
    pub name: String,
    pub path: String,
}

impl ProjectBuiltins {
    /// The project folder as the adapter names it, and its last segment: what the CLI gives after
    /// `-C <project>` and the API for the folder the CLI registered, so both plan alike.
    pub fn of_folder(folder: &Path) -> Self {
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        Self {
            name: name.into_owned(),
            path: folder.to_string_lossy().into_owned(),
        }
    }
}

/// Everything a fragment can read. Precedence, later wins: the flattened template's variables
/// (defaults, the outer template already winning), then the project's values, then the
/// built-ins, so a variable can never shadow `project`.
#[derive(Debug, Clone)]
pub struct RenderContext {
    values: BTreeMap<String, Value>,
}

impl RenderContext {
    pub fn new(
        template_variables: &BTreeMap<String, String>,
        project_values: &BTreeMap<String, String>,
        project: &ProjectBuiltins,
    ) -> Self {
        let mut values = BTreeMap::new();
        for (name, value) in template_variables.iter().chain(project_values) {
            values.insert(name.clone(), Value::from(value.as_str()));
        }
        values.insert("project".to_string(), project_value(project));
        Self { values }
    }

    /// Whether a fragment reading `name` finds a value.
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    pub(crate) fn as_value(&self) -> Value {
        Value::from_iter(self.values.clone())
    }
}

fn project_value(project: &ProjectBuiltins) -> Value {
    Value::from_iter([
        ("name", Value::from(project.name.as_str())),
        ("path", Value::from(project.path.as_str())),
    ])
}

#[cfg(test)]
mod tests;
