//! Why one entry of a template is refused.

use std::fmt;

use super::quoted;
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
            Self::UnsafeLinkName {
                name,
                version,
                problem,
            } => write!(
                formatter,
                "the linked name {} is refused: {problem} (`{version}`, after the last `@`, is \
                 read as the version)",
                quoted(name)
            ),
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
