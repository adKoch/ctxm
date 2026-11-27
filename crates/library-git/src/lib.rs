//! The local git library adapter (ADR-002, ADR-005, ADR-009): implements the core's
//! `LibraryStore` over a git repository with `git2` (vendored libgit2), reading committed content
//! at a pinned commit, the core's `ReleaseStore`, reading a template's releases from the tags
//! `<template>@<version>` and the library as it was at any commit (`releases.rs`), and the core's
//! `LibraryWriter`, storing each change as one commit on the checked-out branch (`write.rs`), and
//! `ReleaseWriter`, storing a release as one such commit and its tag (`write/release.rs`). It
//! never calls the `git` binary.
//!
//! Layout inside the repository, for the `local/` section (a `sub/<name>/` section follows the
//! same shape when subscriptions arrive):
//!
//! ```text
//! local/templates/<name>/template.toml
//! local/fragments/<path>
//! ```
//!
//! Symlinks are never followed: a symlink as the template file or fragment is an error, and one
//! in the middle of a path leads nowhere (the path is missing).

mod create;
mod error;
mod identity;
mod library;
mod library_at;
mod pin;
mod placement;
mod releases;
mod tree;
mod workdir;
mod write;

#[cfg(test)]
mod tests;

pub use create::CreateError;
pub use error::OpenError;
pub use library::GitLibrary;
