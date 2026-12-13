//! The sentence of each `LibraryError`, its outside text shown in the form asked for (`Names`).

use super::entry_problem::EntryProblem;
use crate::library::names::Names;
use crate::library::paths::PathProblem;
use crate::library::presets::PresetNameProblem;
use crate::library::variables::VariableProblem;
use crate::library::version::{TemplateReference, Version};

/// The most of a refused template name a message shows. No template name an owner writes is this
/// long; a longer one, from a command line or a request, is cut so the line stays readable.
const SHOWN_NAME_LENGTH: usize = 255;

pub(super) fn refused_name(
    names: Names,
    name: &str,
    version: Option<&Version>,
    problem: PathProblem,
) -> String {
    let shown = names.cut(name, SHOWN_NAME_LENGTH);
    let refused = format!("template name `{shown}` is refused: {problem}");
    match version {
        Some(version) => {
            format!("{refused} (`{version}`, after the last `@`, is read as the version)")
        }
        None => refused,
    }
}

pub(super) fn unknown_template(names: Names, template: &str, linked_from: Option<&str>) -> String {
    match linked_from {
        Some(from) => format!(
            "template {} links {}, which does not exist",
            names.quoted(from),
            names.quoted(template)
        ),
        None => format!("template {} does not exist", names.quoted(template)),
    }
}

pub(super) fn unknown_version(
    names: Names,
    reference: &TemplateReference,
    linked_from: Option<&str>,
) -> String {
    let (written, name) = (
        names.quoted(&reference.to_string()),
        names.quoted(reference.name()),
    );
    match linked_from {
        Some(from) => format!(
            "template {} links {written}, which is no release of {name}; link a version it has",
            names.quoted(from)
        ),
        None => format!("{written} is no release of {name}; name a version it has"),
    }
}

pub(super) fn invalid_toml(names: Names, message: &str) -> String {
    format!("template.toml is invalid: {}", names.with_lines(message))
}

pub(super) fn bad_entry(names: Names, entry: &str, problem: &EntryProblem) -> String {
    format!("{}: {}", names.shown(entry), problem.message(names))
}

pub(super) fn bad_variable(names: Names, name: &str, problem: &VariableProblem) -> String {
    format!("variable {} is refused: {problem}", names.quoted(name))
}

pub(super) fn unsupported_format(format: i64) -> String {
    format!("template.toml format {format} is not supported; supported formats are 1 and 2")
}

pub(super) fn bad_preset_name(names: Names, name: &str, problem: PresetNameProblem) -> String {
    format!("preset name {} is refused: {problem}", names.quoted(name))
}

pub(super) fn cycle(names: Names, path: &[String]) -> String {
    let shown: Vec<_> = path.iter().map(|name| names.shown(name)).collect();
    format!("templates link in a cycle: {}", shown.join(" -> "))
}
