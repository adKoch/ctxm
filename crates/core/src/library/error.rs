//! Why a template cannot be flattened. Every variant names the template it is about.

use std::fmt;

use super::paths::PathProblem;
use super::store::StoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    Store(StoreError),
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryProblem {
    /// Neither a `link` nor a `fragment` with its `target`, or both kinds mixed.
    Incomplete,
    MissingFragment(String),
    UnknownMergeType(String),
    UnsafePath {
        field: &'static str,
        path: String,
        problem: PathProblem,
    },
    /// Two entries of one template for the same fragment and target.
    Duplicate,
}

impl From<StoreError> for LibraryError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl fmt::Display for LibraryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => error.fmt(formatter),
            Self::UnknownTemplate {
                template,
                linked_from: Some(from),
            } => write!(
                formatter,
                "template `{from}` links `{template}`, which does not exist"
            ),
            Self::UnknownTemplate { template, .. } => {
                write!(formatter, "template `{template}` does not exist")
            }
            Self::Unreadable { template, message } => {
                write!(
                    formatter,
                    "template `{template}`: template.toml is invalid: {message}"
                )
            }
            Self::Cycle { path } => write!(
                formatter,
                "templates link in a cycle: {}",
                path.join(" -> ")
            ),
            Self::InvalidEntry {
                template,
                entry,
                problem,
            } => write!(formatter, "template `{template}`, {entry}: {problem}"),
        }
    }
}

impl fmt::Display for EntryProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => formatter
                .write_str("an entry is either a `link`, or a `fragment` with its `target`"),
            Self::MissingFragment(path) => {
                write!(formatter, "the library has no fragment `{path}`")
            }
            Self::UnknownMergeType(name) => write!(formatter, "unknown merge type `{name}`"),
            Self::UnsafePath {
                field,
                path,
                problem,
            } => write!(formatter, "{field} `{path}` is refused: {problem}"),
            Self::Duplicate => formatter.write_str("the same fragment and target are listed twice"),
        }
    }
}

impl std::error::Error for LibraryError {}
