//! The read side of the versions port.

use std::fmt;

use super::{AllReleases, Release};
use crate::library::paths::escaped;
use crate::library::store::{LibraryStore, StoreError};

/// Read access to a library's releases and to its past. A template's name reaches the store
/// only checked by `check_relative`, as for `LibraryStore`: the core functions on top take a
/// `TemplateName` (`Releases::of_template`) or a `TemplateReference` (`open_version`), and
/// nothing else.
pub trait ReleaseStore {
    /// Every release of the template, one per version, in any order: the core orders them
    /// (`Releases::of_template`). Empty when the template has no release, whether or not the
    /// library holds the template.
    ///
    /// A release is what the store keeps under exactly `<template>@<version>`, as
    /// `TemplateReference::parse` reads it. Anything else is left out, never repaired: a text
    /// outside the version grammar, and a release of another template (`coding-extra@1.0` is
    /// none of `coding`). A release that records no time of its own (a tag made by hand
    /// without one) has the time of the commit it marks. A release on anything but a commit is
    /// an error, never left out: the version exists and cannot be read.
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError>;

    /// Every release the library holds, of every template, from one reading of the store: for
    /// each template what `list_releases` answers for it, its error included, so a release that
    /// cannot be read fails its own template and no other. A caller that asks about many
    /// templates reads the store once this way (`read_listed_once`). The error returned here is the
    /// one every `list_releases` would give: the store cannot list its releases at all.
    fn list_all_releases(&self) -> Result<AllReleases, StoreError>;

    /// The library as it was at the commit, with the commit's full id, or `None` when it holds
    /// no commit with this id.
    ///
    /// `commit` is a commit id as `history::is_commit_id` reads one, the check every store uses
    /// and `open_at` too: 4 to 40 hexadecimal digits in either case, a full id or an
    /// abbreviation of one. Nothing else is looked up: a branch, a tag (a release's own too) or
    /// a revision expression gives `None` whatever it points to, so what is read at a commit
    /// can never move (ADR-005). An abbreviation that fits several commits is refused as
    /// `Ambiguous`, never a guess. The id of anything else a store holds (in git: a tag object,
    /// a file) opens nothing, and makes no abbreviation ambiguous.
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
            Self::Ambiguous { commit } => formatter.write_str(&ambiguous_commit(&escaped(commit))),
            Self::Store(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for OpenCommitError {}

/// The sentence for an abbreviation that fits several commits, given `commit` as it is to be
/// shown: the words of `OpenCommitError::Ambiguous`, which a pin asked for now repeats when it
/// is refused (`CommitPinRefusal`).
pub(super) fn ambiguous_commit(commit: &str) -> String {
    format!("the commit id \"{commit}\" is ambiguous in the library; use more digits")
}

/// The library as it was at one commit, with that commit's full id: what a pin records, also
/// when the commit was named by an abbreviation.
pub struct LibraryAtCommit<'a> {
    /// The full id: 40 hexadecimal digits, lower case.
    pub commit: String,
    pub library: Box<dyn LibraryStore + 'a>,
}
