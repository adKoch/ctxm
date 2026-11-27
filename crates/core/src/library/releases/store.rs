//! The read side of the versions port.

use std::fmt;

use super::Release;
use crate::library::paths::escaped;
use crate::library::store::{LibraryStore, StoreError};

/// Read access to a library's releases and to its past. A template's name reaches the store
/// only from a `TemplateReference`, which checked it by `check_relative` as for `LibraryStore`;
/// the core functions on top (`Releases::read`, `open_version`) take nothing else.
pub trait ReleaseStore {
    /// Every release of the template, one per version, in any order: the core orders them
    /// (`Releases::read`). Empty when the template has no release, whether or not the library
    /// holds the template.
    ///
    /// A release is what the store keeps under exactly `<template>@<version>`, as
    /// `TemplateReference::parse` reads it. Anything else is left out, never repaired: a text
    /// outside the version grammar, and a release of another template (`coding-extra@1.0` is
    /// none of `coding`). A release that records no time of its own (a tag made by hand
    /// without one) has the time of the commit it marks. A release on anything but a commit is
    /// an error, never left out: the version exists and cannot be read.
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError>;

    /// The library as it was at the commit, with the commit's full id, or `None` when it holds
    /// no commit with this id.
    ///
    /// `commit` is a commit id as `open_at` takes one: 4 to 40 hexadecimal digits in either
    /// case, a full id or an abbreviation of one. Nothing else is looked up: a branch, a tag (a
    /// release's own too) or a revision expression gives `None` whatever it points to, so what
    /// is read at a commit can never move (ADR-005). An abbreviation that fits several commits
    /// is refused as `Ambiguous`, never a guess.
    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError>;
}

/// Why `open_commit` gave no answer. Nothing was read either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenCommitError {
    /// The abbreviation fits several commits; more digits name one of them.
    Ambiguous { commit: String },
    /// The store could not answer.
    Store(StoreError),
}

impl From<StoreError> for OpenCommitError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl fmt::Display for OpenCommitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ambiguous { commit } => write!(
                formatter,
                "the commit id \"{}\" is ambiguous in the library; use more digits",
                escaped(commit)
            ),
            Self::Store(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for OpenCommitError {}

/// The library as it was at one commit, with that commit's full id: what a pin records, also
/// when the commit was named by an abbreviation.
pub struct LibraryAtCommit<'a> {
    /// The full id: 40 hexadecimal digits, lower case.
    pub commit: String,
    pub library: Box<dyn LibraryStore + 'a>,
}
