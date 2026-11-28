//! One version fact of a project's template, with the words to print it.

use std::fmt;

use crate::library::{escaped, Version};

/// A template of the project that needs the owner's attention. Its fixed word is `name()`
/// (`words.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectWarning {
    /// The template was never released: the project uses it through a commit pin (REQ-010 f).
    Unreleased { template: String, commit: String },
    /// The project pins `template` to `pinned`, and `latest` is newer.
    NewerVersion {
        template: String,
        pinned: Version,
        latest: Version,
    },
    /// `template`, as the project pinned it, links version `links` of `linked`, whose latest
    /// version is `latest`.
    LinksOlder {
        template: String,
        linked: String,
        links: Version,
        latest: Version,
    },
}

impl fmt::Display for ProjectWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreleased { template, commit } => write!(
                formatter,
                "`{}` was never released; the project uses it at commit `{}`",
                escaped(template),
                escaped(commit)
            ),
            Self::NewerVersion {
                template,
                pinned,
                latest,
            } => write!(
                formatter,
                "`{name}@{pinned}` is used, but the latest is `{name}@{latest}`",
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
