//! The read side of the versions port.

use super::Release;
use crate::library::store::{LibraryStore, StoreError};

/// Read access to a library's releases and to its past. Names are in the canonical form of
/// `check_relative`, checked by the core before they reach the store, as for `LibraryStore`.
pub trait ReleaseStore {
    /// Every release of the template, one per version, in any order: the core orders them
    /// (`Releases::read`). Empty when the template has no release, whether or not the library
    /// holds the template.
    ///
    /// A release is what the store keeps under exactly `<template>@<version>`, as
    /// `TemplateReference::parse` reads it. Anything else is left out, never repaired: a text
    /// outside the version grammar, and a release of another template (`coding-extra@1.0` is
    /// none of `coding`).
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError>;

    /// The library as it was at the commit, or `None` when it holds no commit with this id.
    ///
    /// `commit` is a commit id, as a release lists it or a project recorded it. Nothing else is
    /// looked up: a branch, a tag (a release's own too) or a revision expression gives `None`
    /// whatever it points to, so what is read at a commit can never move (ADR-005). An
    /// abbreviated id that fits several commits is an error, never a guess.
    fn open_commit(&self, commit: &str) -> Result<Option<Box<dyn LibraryStore + '_>>, StoreError>;
}
