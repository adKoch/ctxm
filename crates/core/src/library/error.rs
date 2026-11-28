//! Why a template cannot be flattened. Every variant names the template it is about. Names that
//! come from a template are printed escaped, so they cannot forge lines in a message (ADR-008);
//! `raw_message` gives the same message with them as they are, for an adapter that escapes it.

mod entry_problem;
mod names;

use std::fmt;

use super::paths::PathProblem;
use super::store::StoreError;
use super::variables::VariableProblem;
use super::version::{TemplateReference, Version};

pub use entry_problem::EntryProblem;
pub(crate) use names::Names;

/// The most of a refused template name a message shows. No template name an owner writes is this
/// long; a longer one, from a command line or a request, is cut so the line stays readable.
const SHOWN_NAME_LENGTH: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    Store(StoreError),
    /// The name asked for is not a canonical template name. For a name followed by a version
    /// (`<name>@<version>`) it is the name alone, and `version` is what was read after its last
    /// `@`; `None` for a name read as a whole.
    InvalidName {
        name: String,
        version: Option<Version>,
        problem: PathProblem,
    },
    /// The template, or one it links, is not in the library.
    UnknownTemplate {
        template: String,
        linked_from: Option<String>,
    },
    /// A link, or a caller (`linked_from` is `None`), names a version its template has no
    /// release of.
    UnknownVersion {
        reference: TemplateReference,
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
    /// `entry` is the entry's label as it is (`Item::label`), unescaped.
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

impl LibraryError {
    /// The message with the names it holds unescaped, for an adapter that escapes the whole text
    /// once (a porcelain field). A store failure's text is the store's own, as `Display` gives it.
    pub fn raw_message(&self) -> String {
        self.message(Names::Raw)
    }

    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn message(&self, names: Names) -> String {
        match self {
            Self::Store(error) => error.to_string(),
            Self::InvalidName {
                name,
                version,
                problem,
            } => refused_name(names, name, version.as_ref(), *problem),
            Self::UnknownTemplate {
                template,
                linked_from,
            } => unknown_template(names, template, linked_from.as_deref()),
            Self::UnknownVersion {
                reference,
                linked_from,
            } => unknown_version(names, reference, linked_from.as_deref()),
            Self::Unreadable { template, message } => unreadable(names, template, message),
            Self::Cycle { path } => cycle(names, path),
            Self::InvalidEntry {
                template,
                entry,
                problem,
            } => format!(
                "template {}, {}: {}",
                names.quoted(template),
                names.shown(entry),
                problem.message(names)
            ),
            Self::InvalidVariable {
                template,
                name,
                problem,
            } => format!(
                "template {}: variable {} is refused: {problem}",
                names.quoted(template),
                names.quoted(name)
            ),
        }
    }
}

impl From<StoreError> for LibraryError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl fmt::Display for LibraryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message(Names::Escaped))
    }
}

/// The text escaped, cut after `length` characters with `...` so a huge input cannot flood a
/// one-line message.
pub(crate) fn escaped_cut(text: &str, length: usize) -> String {
    Names::Escaped.cut(text, length)
}

fn refused_name(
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

fn unknown_template(names: Names, template: &str, linked_from: Option<&str>) -> String {
    match linked_from {
        Some(from) => format!(
            "template {} links {}, which does not exist",
            names.quoted(from),
            names.quoted(template)
        ),
        None => format!("template {} does not exist", names.quoted(template)),
    }
}

fn unknown_version(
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

fn unreadable(names: Names, template: &str, message: &str) -> String {
    format!(
        "template {}: template.toml is invalid: {}",
        names.quoted(template),
        names.with_lines(message)
    )
}

fn cycle(names: Names, path: &[String]) -> String {
    let shown: Vec<_> = path.iter().map(|name| names.shown(name)).collect();
    format!("templates link in a cycle: {}", shown.join(" -> "))
}

impl std::error::Error for LibraryError {}
