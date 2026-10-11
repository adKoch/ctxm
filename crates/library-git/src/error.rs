//! Why a library could not be opened.

use std::fmt;
use std::path::PathBuf;

/// The adapter could not be opened; nothing was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// The path is not a git repository, or it could not be opened.
    NotARepository { path: PathBuf, reason: String },
    /// The repository has no commit with this name (or no commit at all for the current one).
    UnknownCommit { path: PathBuf, commit: String },
}

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotARepository { path, reason } => {
                write!(
                    formatter,
                    "{} is not a git repository: {reason}",
                    path.display()
                )
            }
            Self::UnknownCommit { path, commit } => {
                write!(
                    formatter,
                    "the library {} has no commit {commit:?}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for OpenError {}
