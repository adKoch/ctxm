//! Why one entry of a template is refused.

use std::fmt;

use crate::library::names::Names;
use crate::library::paths::PathProblem;
use crate::library::version::Version;
use crate::merge_type::MergeType;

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
    /// A link `<name>@<version>` whose name is refused: `name` is the text before the last `@`,
    /// `version` what was read after it.
    UnsafeLinkName {
        name: String,
        version: Version,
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

impl EntryProblem {
    /// The reason, with the names it holds shown as `names` says (`LibraryError::raw_message`).
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    pub(crate) fn message(&self, names: Names) -> String {
        match self {
            Self::Incomplete => "an entry is a `link`, or a `fragment` with a `target`".to_string(),
            Self::LinkWithSettings => "a `link` entry takes no other key".to_string(),
            Self::MissingFragment(path) => {
                format!("the library has no fragment {}", names.quoted(path))
            }
            Self::UnknownMergeType(name) => format!("unknown merge type {}", names.quoted(name)),
            Self::UnsafePath {
                field,
                path,
                problem,
            } => format!("{field} {} is refused: {problem}", names.quoted(path)),
            Self::UnsafeLinkName {
                name,
                version,
                problem,
            } => format!(
                "the linked name {} is refused: {problem} (`{version}`, after the last `@`, is \
                 read as the version)",
                names.quoted(name)
            ),
            Self::Duplicate => "the same fragment and target are listed twice".to_string(),
            Self::UnsupportedMergeType {
                target,
                handler,
                merge_type,
            } => format!(
                "target {}: the {handler} handler does not support the merge type `{merge_type}`",
                names.quoted(target)
            ),
        }
    }
}

impl fmt::Display for EntryProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message(Names::Escaped))
    }
}
