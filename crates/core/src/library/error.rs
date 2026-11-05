//! Why a template cannot be flattened. Every variant names the template it is about. Names that
//! come from a template are printed escaped, so they cannot forge lines in a message (ADR-008).

use std::fmt;

use super::paths::{escaped, escaped_keeping_lines, PathProblem};
use super::store::StoreError;
use super::variables::VariableProblem;
use crate::merge_type::MergeType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    Store(StoreError),
    /// The name asked for is not a canonical template name.
    InvalidName {
        name: String,
        problem: PathProblem,
    },
    /// The template, or one it links, is not in the library.
    UnknownTemplate {
        template: String,
        linked_from: Option<String>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryProblem {
    /// Neither a `link` nor a `fragment` with its `target`.
    Incomplete,
    /// A `link` entry with another key beside it.
    LinkWithSettings,
    MissingFragment(String),
    UnknownMergeType(String),
    UnsafePath {
        field: &'static str,
        path: String,
        problem: PathProblem,
    },
    /// Two entries of one template for the same fragment and target.
    Duplicate,
    /// The handler of a file's target does not offer the entry's merge type (ADR-011), so every
    /// apply would refuse it.
    UnsupportedMergeType {
        target: String,
        handler: &'static str,
        merge_type: MergeType,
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

fn refused_name(name: &str, problem: PathProblem) -> String {
    format!("template name {} is refused: {problem}", quoted(name))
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

impl fmt::Display for EntryProblem {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => {
                formatter.write_str("an entry is a `link`, or a `fragment` with a `target`")
            }
            Self::LinkWithSettings => formatter.write_str("a `link` entry takes no other key"),
            Self::MissingFragment(path) => {
                write!(formatter, "the library has no fragment {}", quoted(path))
            }
            Self::UnknownMergeType(name) => {
                write!(formatter, "unknown merge type {}", quoted(name))
            }
            Self::UnsafePath {
                field,
                path,
                problem,
            } => write!(formatter, "{field} {} is refused: {problem}", quoted(path)),
            Self::Duplicate => formatter.write_str("the same fragment and target are listed twice"),
            Self::UnsupportedMergeType {
                target,
                handler,
                merge_type,
            } => write!(
                formatter,
                "target {}: the {handler} handler does not support the merge type `{merge_type}`",
                quoted(target)
            ),
        }
    }
}

impl std::error::Error for LibraryError {}
