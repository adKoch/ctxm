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

/// The four string-valued variable layers of one template instance, from lowest to highest
/// precedence before `project` built-ins:
/// 1. `template_defaults` — flattened template `[variables]` defaults
/// 2. `preset_values` — composed instance presets (already merged in order, later wins)
/// 3. `project_values` — project-wide values
/// 4. `instance_values` — instance-scoped values
#[derive(Debug, Default, Clone)]
pub struct VariableLayers<'a> {
    pub template_defaults: Option<&'a BTreeMap<String, String>>,
    pub preset_values: Option<&'a BTreeMap<String, String>>,
    pub project_values: Option<&'a BTreeMap<String, String>>,
    pub instance_values: Option<&'a BTreeMap<String, String>>,
}

/// Everything a fragment or format-2 target expression can read. Precedence, later wins:
/// `template defaults` < `instance presets (in order)` < `project-wide values`
/// < `instance-scoped values` < `project built-ins`, so a variable can never shadow `project`.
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
        Self::from_layers(
            VariableLayers {
                template_defaults: Some(template_variables),
                project_values: Some(project_values),
                ..Default::default()
            },
            Some(project),
        )
    }

    /// Builds a context with the 5-layer precedence (`template defaults` < `instance presets` <
    /// `project-wide values` < `instance-scoped values` < `project built-ins`). When `project` is
    /// `None` (for example in `ctxm show`, which has no project folder), `project.*` is omitted so
    /// expressions reading `project.name` report it as unfilled.
    pub fn from_layers(layers: VariableLayers<'_>, project: Option<&ProjectBuiltins>) -> Self {
        let mut values = BTreeMap::new();
        for layer in [
            layers.template_defaults,
            layers.preset_values,
            layers.project_values,
            layers.instance_values,
        ]
        .into_iter()
        .flatten()
        {
            insert_strings(&mut values, layer);
        }
        if let Some(project) = project {
            values.insert("project".to_string(), project_value(project));
        }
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

fn insert_strings(target: &mut BTreeMap<String, Value>, layer: &BTreeMap<String, String>) {
    for (name, value) in layer {
        if name != "project" {
            target.insert(name.clone(), Value::from(value.as_str()));
        }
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
