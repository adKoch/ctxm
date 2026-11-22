//! The write side of the versions port: storing a release.

use std::fmt;

use super::Release;
use crate::library::paths::escaped;
use crate::library::version::Version;
use crate::library::writer::WriteError;

/// A release to store: a template, the version it gets and its `template.toml` as released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRelease {
    /// The local template's name, in the canonical form of `check_relative`: the core function
    /// that builds a `NewRelease` takes it from a `TemplateReference`.
    pub template: String,
    pub version: Version,
    /// The whole text of the template's `template.toml` as released: where the template links
    /// another without a version, the released text names the version it stays on (REQ-010
    /// §2.3).
    pub manifest: String,
    /// The library's identifier when the release was planned.
    pub read_at: String,
}

/// Stores releases in the library. It sits beside the write port `LibraryWriter`, for the same
/// adapter to implement.
pub trait ReleaseWriter {
    /// Stores the release as one step and returns it as `ReleaseStore::list_releases` will list
    /// it: its commit holds the released text, its time is the store's clock at this moment.
    ///
    /// Every release is one new change of the library (the git adapter: a commit on the
    /// checked-out branch), and the version is recorded on that change. The released text
    /// replaces the template's `template.toml` in it; a text equal to the stored one makes a
    /// change of no file. So a release always moves the library's identifier, and every plan
    /// made before it, of this template or another, is `Stale` after it.
    ///
    /// Refused: a version the template already has, which is never moved or replaced
    /// (`AlreadyReleased`, REQ-010 §3); a library that changed since `read_at` (`Stale`); a
    /// name that is no local template (`UnknownTemplate`); a `template.toml` with changes of
    /// the user that are not committed (`Unsaved`); a library with no branch checked out
    /// (`DetachedHead`).
    ///
    /// Either the text and the version are both stored or nothing is: on an error the library,
    /// its releases and whatever the user keeps beside it are as they were.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError>;
}

/// Why a release was not stored. Whatever the reason, nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseError {
    /// The template already has this version, and a released version never changes.
    AlreadyReleased { template: String, version: Version },
    /// A reason any write to the library can have (`WriteError`).
    Write(WriteError),
}

impl From<WriteError> for ReleaseError {
    fn from(error: WriteError) -> Self {
        Self::Write(error)
    }
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyReleased { template, version } => write!(
                formatter,
                "`{}@{version}` is already released, and a released version never changes; \
                 release another version, nothing was written",
                escaped(template)
            ),
            Self::Write(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ReleaseError {}
