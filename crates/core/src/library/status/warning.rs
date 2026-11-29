//! One warning of the library's status: a fact about a template, with the words to print it.

use std::fmt;

use crate::library::error::LibraryError;
use crate::library::names::Names;
use crate::library::paths::escaped;
use crate::library::version::Version;

/// A template that needs the owner's attention. Its fixed word is `name()` (`words.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryWarning {
    /// The template was never released; a project uses it only through a commit pin (REQ-010 f).
    Unreleased { template: String },
    /// The template's files differ from its latest version `latest`; `change` says how.
    Unversioned {
        template: String,
        latest: Version,
        change: ChangeSinceLatest,
    },
    /// The template links version `links` of `linked`, whose latest version is `latest`.
    LinksOlder {
        template: String,
        linked: String,
        links: Version,
        latest: Version,
    },
    /// The status cannot read the template (its `template.toml`, or a link's name): `error` says
    /// why. Its other warnings are not known, and the other templates are still listed.
    Unreadable {
        template: String,
        error: LibraryError,
    },
}

/// What differs in an unversioned template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeSinceLatest {
    /// A file the owner writes changed.
    Edited,
    /// Nothing the owner writes changed; its links without a version would be released at the
    /// newer versions of the templates they link.
    NewerLinks,
}

impl fmt::Display for LibraryWarning {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreleased { template } => {
                write!(formatter, "`{}` was never released", escaped(template))
            }
            Self::Unversioned {
                template,
                latest,
                change,
            } => write!(
                formatter,
                "`{name}` has changes since `{name}@{latest}`{why}",
                name = escaped(template),
                why = reason(*change)
            ),
            Self::LinksOlder {
                template,
                linked,
                links,
                latest,
            } => write!(
                formatter,
                "`{}` links `{linked}@{links}`, but the latest is `{linked}@{latest}`",
                escaped(template),
                linked = escaped(linked)
            ),
            Self::Unreadable { template, error } => write!(
                formatter,
                "`{}` cannot be read: {}",
                escaped(template),
                reason_on_one_line(error)
            ),
        }
    }
}

fn reason(change: ChangeSinceLatest) -> &'static str {
    match change {
        ChangeSinceLatest::Edited => "",
        ChangeSinceLatest::NewerLinks => ": its links would be released at newer versions",
    }
}

/// What is wrong, on one line, the template not named again: the line names it already. A TOML
/// error spans lines, and a warning is one: its message is escaped whole, so a backslash is
/// written `\\` and a line break `\n`, and a written `\n` is not one. Names are escaped as in any
/// line, and the core's own words stay as written (`Names::OneLine`).
fn reason_on_one_line(error: &LibraryError) -> String {
    match error {
        LibraryError::Store(store) => escaped(&store.to_string()),
        _ => error
            .problem_inside(Names::OneLine)
            .unwrap_or_else(|| error.message(Names::OneLine)),
    }
}
