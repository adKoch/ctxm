//! Names of template variables. A template can only reach a variable whose name is an identifier,
//! so any other name is refused when `template.toml` is read (ADR-007).

use std::collections::BTreeMap;
use std::fmt;

use super::error::LibraryError;

/// The built-in `project` (`project.name`, `project.path`) and the words Jinja reads as literals or
/// operators, which `{{ name }}` would never resolve to a variable.
const RESERVED_NAMES: [&str; 8] = [
    "project", "true", "false", "none", "True", "False", "None", "not",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableProblem {
    /// Not `[A-Za-z_][A-Za-z0-9_]*`, so `{{ name }}` could not reach it.
    NotIdentifier,
    /// The name belongs to a built-in.
    Reserved,
}

impl fmt::Display for VariableProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotIdentifier => {
                "a variable name is letters, digits and `_`, not starting with a digit"
            }
            Self::Reserved => "the name is reserved for a built-in",
        })
    }
}

/// Checks that `name` is a valid, non-reserved template variable name.
pub fn check_variable_name(name: &str) -> Result<(), VariableProblem> {
    match problem_with(name) {
        Some(problem) => Err(problem),
        None => Ok(()),
    }
}

/// Refuses the first variable name a fragment could not use.
pub(crate) fn check_names(
    template: &str,
    variables: &BTreeMap<String, String>,
) -> Result<(), LibraryError> {
    for name in variables.keys() {
        if let Some(problem) = problem_with(name) {
            return Err(LibraryError::InvalidVariable {
                template: template.to_string(),
                name: name.clone(),
                problem,
            });
        }
    }
    Ok(())
}

pub(crate) fn problem_with(name: &str) -> Option<VariableProblem> {
    if !is_identifier(name) {
        return Some(VariableProblem::NotIdentifier);
    }
    RESERVED_NAMES
        .contains(&name)
        .then_some(VariableProblem::Reserved)
}

fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    let starts_well = characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_');
    starts_well && characters.all(|next| next.is_ascii_alphanumeric() || next == '_')
}
