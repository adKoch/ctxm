//! What a project records of the library each template is read from: a released version with
//! the commit its release named, or a library commit (REQ-010 §2.6, A1.4). The lock keeps one pin
//! per template (format 8); a lock from before keeps commit pins only.
//! The page: `wiki/pages/core/history/version-pins/README.md`.

mod released;

use std::fmt;

pub use released::{check_version_pins, PinError, RecordedPin};

use crate::library::{escaped, Version, VersionError};

/// The shortest and the longest commit id a pin holds: the abbreviation git accepts first and a
/// full id, as `ReleaseStore::open_commit` and the git adapter's `open_at` take them.
const SHORTEST_COMMIT_ID: usize = 4;
const LONGEST_COMMIT_ID: usize = 40;

/// The library one template of a project is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplatePin {
    /// A released version, with the commit its release named when the project recorded it. The
    /// release must still name that commit (`check_version_pins`): a released version never
    /// changes, so a tag that moved is refused, never followed.
    Version { version: Version, commit: String },
    /// A library commit: the only pin before lock format 8, and one the owner may choose.
    Commit(String),
}

impl TemplatePin {
    /// The commit the template is read at: the version's recorded commit, or the commit itself.
    pub fn commit(&self) -> &str {
        match self {
            Self::Version { commit, .. } | Self::Commit(commit) => commit,
        }
    }

    /// The version pinned, or `None` for a commit pin.
    pub fn version(&self) -> Option<&Version> {
        match self {
            Self::Version { version, .. } => Some(version),
            Self::Commit(_) => None,
        }
    }

    /// The pin a stored `version` and `commit` name, the form the lock and a draft both keep: a
    /// version pin when `version` is given, else a commit pin. The commit is checked apart
    /// (`pin_problem`), so a refused version is the only problem here.
    pub(crate) fn from_stored(version: Option<&str>, commit: String) -> Result<Self, PinProblem> {
        let Some(text) = version else {
            return Ok(Self::Commit(commit));
        };
        match Version::parse(text) {
            Ok(version) => Ok(Self::Version { version, commit }),
            Err(error) => Err(PinProblem::Version(error)),
        }
    }
}

/// Whether `text` names a commit by its id, full or abbreviated: 4 to 40 hex digits, either
/// case. A branch, a tag and a revision expression (`HEAD~1`) are none, so a pin cannot move.
pub fn is_commit_id(text: &str) -> bool {
    (SHORTEST_COMMIT_ID..=LONGEST_COMMIT_ID).contains(&text.len())
        && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Whether `text` names a commit by its full id: 40 hex digits, either case, as a release names
/// its commit.
pub fn is_full_commit_id(text: &str) -> bool {
    text.len() == LONGEST_COMMIT_ID && is_commit_id(text)
}

/// Why a template's pin in the lock is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinProblem {
    /// The commit is not a commit id (`is_commit_id`).
    NotACommitId(String),
    /// The commit beside a version is not a full commit id (`is_full_commit_id`): it is the id
    /// the release named.
    NotAFullCommitId(String),
    /// The version is outside the grammar (`Version::parse`).
    Version(VersionError),
}

impl fmt::Display for PinProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotACommitId(commit) => write!(
                formatter,
                "commit `{}` is not a commit id: a pin names a commit by 4 to 40 hex digits, \
                 never by a branch, a tag or a revision",
                escaped(commit)
            ),
            Self::NotAFullCommitId(commit) => write!(
                formatter,
                "commit `{}` beside a version is not a full commit id: a version pin names the \
                 commit its release named, by 40 hex digits",
                escaped(commit)
            ),
            Self::Version(error) => error.fmt(formatter),
        }
    }
}
