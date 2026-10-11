//! Why a library could not be opened.

use std::fmt;
use std::path::PathBuf;

/// The adapter could not be opened; nothing was read. Paths and commits are printed escaped
/// (`{:?}`), so a hostile name cannot forge terminal lines or escape sequences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// The path is not a git repository, or it could not be opened.
    NotARepository { path: PathBuf, reason: String },
    /// The repository has no commit with this id (or no commit at all for the current one).
    UnknownCommit { path: PathBuf, commit: String },
    /// The text is not a commit id: a pin is 4 to 40 hexadecimal digits, never a branch or a revision.
    NotACommitId { path: PathBuf, commit: String },
    /// A short id that starts several objects; a longer one is needed.
    AmbiguousCommit { path: PathBuf, commit: String },
}

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotARepository { path, reason } => {
                write!(formatter, "{path:?} is not a git repository: {reason:?}")
            }
            Self::UnknownCommit { path, commit } => {
                write!(formatter, "the library {path:?} has no commit {commit:?}")
            }
            Self::NotACommitId { path, commit } => write!(
                formatter,
                "{commit:?} is not a commit id (4 to 40 hexadecimal digits) for the library {path:?}"
            ),
            Self::AmbiguousCommit { path, commit } => write!(
                formatter,
                "the commit id {commit:?} is ambiguous in the library {path:?}; use more digits"
            ),
        }
    }
}

impl std::error::Error for OpenError {}
