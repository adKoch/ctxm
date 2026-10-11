//! The values a fragment can read: template variables, project values and the built-ins.

use std::collections::BTreeMap;

use minijinja::Value;

/// The built-in `project.name` and `project.path`, given by the caller (ADR-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBuiltins {
    pub name: String,
    pub path: String,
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
