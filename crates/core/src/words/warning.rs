//! The fixed words of warnings: why a fragment was skipped (a plan's `warning` record, the API's
//! `Warning`), and what the library's status and a project's version facts found.

use super::fixed_words;
use crate::handler::{ContentProblem, ContentSource, WarningKind};
use crate::library::{ChangeSinceLatest, LibraryWarning};
use crate::status::ProjectWarning;

fixed_words! {
    impl WarningKind {
        /// The fixed word of a warning; the CLI's review prints the human sentence instead.
        // Over 20 lines: one arm per word, so `WORDS` can be read from the arms.
        pub fn name(&self) -> &'static str {
            match self {
                Self::SkippedExisting => "exists",
                Self::SkippedWithoutMergeType => "no-merge-type",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::InvalidToml,
                } => "existing-invalid-toml",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::InvalidJson,
                } => "existing-invalid-json",
                Self::Unreadable {
                    source: ContentSource::Existing,
                    problem: ContentProblem::NotUtf8Text,
                } => "existing-not-utf8",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::InvalidToml,
                } => "fragment-invalid-toml",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::InvalidJson,
                } => "fragment-invalid-json",
                Self::Unreadable {
                    source: ContentSource::Fragment,
                    problem: ContentProblem::NotUtf8Text,
                } => "fragment-not-utf8",
            }
        }
    }
}

impl LibraryWarning {
    /// What the library's status found: a `library-warning` record's classifying field.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Unreleased { .. } => "unreleased",
            Self::Unversioned { .. } => "unversioned",
            Self::LinksOlder { .. } => "links-older",
            Self::Unreadable { .. } => "unreadable",
        }
    }
}

impl ProjectWarning {
    /// What a project's version facts found: a `version-warning` record's classifying field.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Unreleased { .. } => "unreleased",
            Self::NewerVersion { .. } => "newer-version",
            Self::LinksOlder { .. } => "links-older",
        }
    }
}

impl ChangeSinceLatest {
    /// How an `unversioned` template differs from its latest version: the last field of its
    /// `library-warning` record.
    pub fn name(self) -> &'static str {
        match self {
            Self::Edited => "edited",
            Self::NewerLinks => "newer-links",
        }
    }
}
