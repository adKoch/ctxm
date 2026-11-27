//! One warning of the library's status: a fact about a template, with the words to print it.

use std::fmt;

use crate::library::paths::escaped;
use crate::library::version::Version;

/// A template that needs the owner's attention. Its fixed word is `name()` (`words.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryWarning {
    /// The template was never released; a project uses it only through a commit pin (REQ-010 f).
    Unreleased { template: String },
    /// The template's files differ from its latest version `latest`.
    Unversioned { template: String, latest: Version },
    /// The template links version `links` of `linked`, whose latest version is `latest`.
    LinksOlder {
        template: String,
        linked: String,
        links: Version,
        latest: Version,
    },
}

impl fmt::Display for LibraryWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreleased { template } => {
                write!(formatter, "`{}` was never released", escaped(template))
            }
            Self::Unversioned { template, latest } => write!(
                formatter,
                "`{name}` has changes since `{name}@{latest}`",
                name = escaped(template)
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
        }
    }
}
