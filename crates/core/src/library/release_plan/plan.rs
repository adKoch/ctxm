//! The result of planning a release: what the writer is given, and the review the owner reads
//! before it is stored.

use super::identity::identify;
use crate::library::releases::{NewRelease, Release};

/// A release of a template, checked and ready to be stored, with its review (REQ-010 §2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasePlan {
    id: String,
    release: NewRelease,
    since: Option<Release>,
    review: Vec<ReviewedFile>,
}

/// One file of the template that the release changes, as it is at the latest version and as it
/// will be released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewedFile {
    pub file: TemplateFile,
    /// `None` when the latest version has no such file, and for every file of a first release.
    pub before: Option<FileState>,
    /// `None` when the released template no longer has the file.
    pub after: Option<FileState>,
}

/// A file of a template: its `template.toml`, or a fragment file at its path in the library's
/// fragments. Sorted, the `template.toml` comes first, then the fragment files by path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TemplateFile {
    Manifest,
    Fragment(String),
}

/// A file's content and its executable mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileState {
    pub bytes: Vec<u8>,
    pub executable: bool,
}

/// What the release does to a file of the template; its word is `name()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseChange {
    Create,
    Modify,
    Remove,
}

impl ReleasePlan {
    pub(super) fn new(
        release: NewRelease,
        since: Option<Release>,
        review: Vec<ReviewedFile>,
    ) -> Self {
        let id = identify(&release, since.as_ref(), &review);
        Self {
            id,
            release,
            since,
            review,
        }
    }

    /// Hex SHA-256 of the release, the library's identifier it was planned at, the latest
    /// version before it and every reviewed file: a plan made again on a library that changed
    /// since gives another, so `--yes` stores only the plan a `--dry-run` showed (ADR-014).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What `ReleaseWriter::store_release` is given.
    pub fn release(&self) -> &NewRelease {
        &self.release
    }

    /// The latest version before this release; `None` for a first release.
    pub fn since(&self) -> Option<&Release> {
        self.since.as_ref()
    }

    /// The files the release changes since `since`, every file of the template for a first
    /// release, in `TemplateFile` order. Never empty.
    pub fn review(&self) -> &[ReviewedFile] {
        &self.review
    }
}

impl ReviewedFile {
    pub fn change(&self) -> ReleaseChange {
        match (&self.before, &self.after) {
            (None, _) => ReleaseChange::Create,
            (_, None) => ReleaseChange::Remove,
            _ => ReleaseChange::Modify,
        }
    }
}
