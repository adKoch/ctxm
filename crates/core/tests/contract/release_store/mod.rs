//! The contract cases of the versions port (`ReleaseStore`, `ReleaseWriter`): one set, run on
//! the in-memory double and on every adapter, so the two cannot answer differently
//! (`.claude/rules/multi-component.md`, rule 12).
//!
//! This folder belongs to neither side's module tree. A side has a module that names the
//! port's module `port` (`crate::library` in the core, `ctxm_core::library` in an adapter),
//! defines `Side`, a type implementing `ContractSide`, and includes this file with `#[path]`
//! as its child module. The cases reach the port and the side only through `super`, and build
//! every library through `ContractSide`, so a case is written once and runs wherever it is
//! included. The guide:
//! `wiki/pages/core/library/versions/port/extending/contract-cases.md`.

mod reads;
mod writes;

use std::fmt::Debug;

use super::port::{LibraryStore, Release, ReleaseStore, ReleaseWriter};
use super::Side;

/// What a side builds for the cases: a library of one template, `coding`, with a past. Each
/// builder sets up one state the contract speaks of, in the port's terms; how the side holds
/// it (a list in memory, a repository with tags) stays behind it.
pub trait ContractSide: Sized {
    /// The side's implementation of the port.
    type Store: ReleaseStore + ReleaseWriter;
    /// Everything a write could change, to compare before and after a refusal.
    type Kept: PartialEq + Debug;

    /// A library whose first commit holds `coding` with this `template.toml` text.
    fn holding_coding(text: &str) -> Self;

    /// The library moves on: a commit where `coding` has this text.
    fn with_commit(self, coding: &str) -> Self;

    /// A release of the commit the library is at, made beside `store_release` (by hand, in a
    /// real library) and released at that second.
    fn with_release(self, template: &str, version: &str, second: i64) -> Self;

    /// The library holding several commits whose ids start with the same digits, and those
    /// digits: an abbreviation that names no single commit.
    fn with_commits_sharing_digits(self) -> (Self, String);

    fn store(&self) -> &Self::Store;

    /// The full id of the commit the library is at now, as a plan records it.
    fn commit(&self) -> String;

    fn kept(&self) -> Self::Kept;
}

/// The releases of the template as the store lists them, in an order a case can compare: the
/// port promises none.
fn listed(library: &Side, template: &str) -> Vec<Release> {
    let listed = library.store().list_releases(template);
    by_version(listed.unwrap_or_else(|error| panic!("{error}")))
}

fn by_version(mut releases: Vec<Release>) -> Vec<Release> {
    releases.sort_by_key(|release| release.version.to_string());
    releases
}

/// The text of `coding` in the library as it was at the commit.
fn coding_at(library: &Side, commit: &str) -> Option<String> {
    let opened = library.store().open_commit(commit);
    let at_commit = opened.unwrap_or_else(|error| panic!("{error}"))?;
    let content: &dyn LibraryStore = at_commit.library.as_ref();
    content.read_template("coding").expect("the template read")
}
