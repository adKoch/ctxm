//! Why a template cannot be flattened. Every variant names the template it is about. Names that
//! come from a template are printed escaped, so they cannot forge lines in a message (ADR-008).

mod entry_problem;

use std::fmt;

use super::paths::{escaped, escaped_keeping_lines, PathProblem};
use super::store::StoreError;
use super::variables::VariableProblem;
use super::version::TemplateReference;

pub use entry_problem::EntryProblem;

/// The most of a refused template name a message shows. No template name an owner writes is this
/// long; a longer one, from a command line or a request, is cut so the line stays readable.
const SHOWN_NAME_LENGTH: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    Store(StoreError),
    /// The name asked for is not a canonical template name. For a name followed by a version
    /// (`<name>@<version>`) it is the name alone.
    InvalidName {
        name: String,
        problem: PathProblem,
    },
    /// The template, or one it links, is not in the library.
    UnknownTemplate {
        template: String,
        linked_from: Option<String>,
    },
    /// A link names a version its template has no release of.
    UnknownVersion {
        reference: TemplateReference,
        linked_from: String,
    },
    /// `template.toml` is not valid TOML or does not follow the format.
    Unreadable {
        template: String,
        message: String,
    },
    /// The links lead back to a template being flattened; `path` runs from it back to itself.
    Cycle {
        path: Vec<String>,
    },
    InvalidEntry {
        template: String,
        entry: String,
        problem: EntryProblem,
    },
    /// A `[variables]` name a fragment could not reach, or a reserved one.
    InvalidVariable {
        template: String,
        name: String,
        problem: VariableProblem,
    },
}

impl From<StoreError> for LibraryError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl fmt::Display for LibraryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Store(error) => error.to_string(),
            Self::InvalidName { name, problem } => refused_name(name, *problem),
            Self::UnknownTemplate {
                template,
                linked_from,
            } => unknown_template(template, linked_from.as_deref()),
            Self::UnknownVersion {
                reference,
                linked_from,
            } => unknown_version(reference, linked_from),
            Self::Unreadable { template, message } => unreadable(template, message),
            Self::Cycle { path } => cycle(path),
            Self::InvalidEntry {
                template,
                entry,
                problem,
            } => format!("template {}, {entry}: {problem}", quoted(template)),
            Self::InvalidVariable {
                template,
                name,
                problem,
            } => format!(
                "template {}: variable {} is refused: {problem}",
                quoted(template),
                quoted(name)
            ),
        };
        formatter.write_str(&message)
    }
}

/// A name between backticks, escaped.
fn quoted(text: &str) -> String {
    format!("`{}`", escaped(text))
}

/// The text escaped, cut after `length` characters with `...` so a huge input cannot flood a
/// one-line message.
pub(crate) fn escaped_cut(text: &str, length: usize) -> String {
    let start: String = text.chars().take(length).collect();
    match start.len() < text.len() {
        true => format!("{}...", escaped(&start)),
        false => escaped(&start),
    }
}

fn refused_name(name: &str, problem: PathProblem) -> String {
    let shown = escaped_cut(name, SHOWN_NAME_LENGTH);
    format!("template name `{shown}` is refused: {problem}")
}

fn unknown_template(template: &str, linked_from: Option<&str>) -> String {
    match linked_from {
        Some(from) => format!(
            "template {} links {}, which does not exist",
            quoted(from),
            quoted(template)
        ),
        None => format!("template {} does not exist", quoted(template)),
    }
}

fn unknown_version(reference: &TemplateReference, linked_from: &str) -> String {
    format!(
        "template {} links {}, which is no release of {}; link a version it has",
        quoted(linked_from),
        quoted(&reference.to_string()),
        quoted(reference.name())
    )
}

fn unreadable(template: &str, message: &str) -> String {
    format!(
        "template {}: template.toml is invalid: {}",
        quoted(template),
        escaped_keeping_lines(message)
    )
}

fn cycle(path: &[String]) -> String {
    let names: Vec<_> = path.iter().map(|name| escaped(name)).collect();
    format!("templates link in a cycle: {}", names.join(" -> "))
}

impl std::error::Error for LibraryError {}
