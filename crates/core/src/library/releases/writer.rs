//! The write side of the versions port: storing a release.

use std::fmt;

use super::{Release, TemplateName, Unfinished};
use crate::library::paths::escaped;
use crate::library::version::Version;
use crate::library::writer::WriteError;

/// A release to store: a template, the version it gets and its `template.toml` as released.
/// `plan_release` builds one (`ReleasePlan::release`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRelease {
    /// The local template's name, checked: no unchecked name reaches `store_release`.
    pub template: TemplateName,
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
    /// A release made outside ctxm (a tag added by hand) moves no identifier, so a plan made
    /// before it is not `Stale`: a link the plan wrote as the version that was the latest then
    /// stays on it (the owner accepted this limit, Q-O11). Only the same version made by hand
    /// is refused, as `AlreadyReleased`.
    ///
    /// Refused: a version the template already has, which is never moved or replaced
    /// (`AlreadyReleased`, REQ-010 §3); a library that changed since `read_at` (`Stale`); a
    /// name that is no local template (`UnknownTemplate`); a `template.toml` with changes of
    /// the user that are not committed (`Unsaved`); a library with no branch checked out
    /// (`DetachedHead`); a release name only the store knows it cannot hold (`UnusableName`).
    ///
    /// Either the text and the version are both stored or nothing is: on an error the library,
    /// its releases and whatever the user keeps beside it are as they were. The one exception
    /// is `Unfinished`: the store stopped after it began to write and could not take all of it
    /// back, and it names what is left.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError>;
}

/// Why a release was not stored. For every reason but `Unfinished`, nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseError {
    /// The template already has this version, and a released version never changes.
    AlreadyReleased { template: String, version: Version },
    /// The store cannot hold a release of this name, for `reason` (boxed: its facts would make
    /// every `ReleaseError` large).
    UnusableName {
        template: String,
        version: Version,
        reason: Box<NameRefusal>,
    },
    /// A reason any write to the library can have (`WriteError`).
    Write(WriteError),
    /// The release stopped after it began to write, and taking that back failed: the tag or
    /// the file it names is left (boxed, like `UnusableName`'s reason).
    Unfinished(Box<Unfinished>),
}

/// Why the store cannot hold the name `<template>@<version>` of a release. The git adapter
/// knows these; the core cannot tell them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameRefusal {
    /// Git's rules for a reference name refuse the name as a tag name (`git check-ref-format`).
    ReferenceRules,
    /// The name sits beside the release `template@version`: as a folder of tags under that
    /// tag's name, or as that tag's name over a folder of tags (`team@2.0/more@1.0` and
    /// `team@2.0`), and git cannot hold a tag and a folder of tags under one name.
    BesideRelease { template: String, version: Version },
    /// The name sits beside the tag `tag`, which is no release, in the same way (a tag `group`
    /// and the release `group/inner@1.0`).
    BesideTag { tag: String },
}

impl fmt::Display for NameRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReferenceRules => formatter.write_str("git's rules for a tag name refuse it"),
            Self::BesideRelease { template, version } => write!(
                formatter,
                "it would sit beside the release `{}@{version}`, and git cannot hold a tag \
                 and a folder of tags under one name",
                escaped(template)
            ),
            Self::BesideTag { tag } => write!(
                formatter,
                "it would sit beside the tag `{}`, and git cannot hold a tag and a folder of \
                 tags under one name",
                escaped(tag)
            ),
        }
    }
}

impl From<WriteError> for ReleaseError {
    fn from(error: WriteError) -> Self {
        Self::Write(error)
    }
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyReleased { template, version } => {
                already_released(formatter, template, version)
            }
            Self::UnusableName {
                template,
                version,
                reason,
            } => write!(
                formatter,
                "the library cannot hold a release named `{}@{version}`: {reason}; rename the \
                 template or release another version, nothing was written",
                escaped(template)
            ),
            Self::Write(error) => error.fmt(formatter),
            Self::Unfinished(left) => left.fmt(formatter),
        }
    }
}

impl std::error::Error for ReleaseError {}

/// The one sentence for a version the template has: the store's refusal and the plan's.
pub(crate) fn already_released(
    formatter: &mut fmt::Formatter<'_>,
    template: &str,
    version: &Version,
) -> fmt::Result {
    write!(
        formatter,
        "`{}@{version}` is already released, and a released version never changes; release \
         another version, nothing was written",
        escaped(template)
    )
}
