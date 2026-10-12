//! The port through which the core writes to the library (ADR-002, ADR-009). It sits next to the
//! read port `LibraryStore`; the git adapter implements both.

use std::fmt;

use super::copy::CopyPlan;
use super::paths::escaped;

/// Stores new templates in the library.
pub trait LibraryWriter {
    /// Stores the plan's template and fragments (none for a template composed by link,
    /// `compose_link`) as one change of the library, and returns its
    /// identifier (the git adapter: the new commit id). Either everything is stored or nothing:
    /// on an error the library, and whatever the user keeps beside it, is as it was.
    fn store_copy(&self, plan: &CopyPlan) -> Result<String, WriteError>;
}

/// Why a plan was not stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// A path of the plan is already in use in the library as it is now, which may be newer than
    /// the library the plan was composed from, or in the user's working tree or staging area.
    Occupied(String),
    /// The library has no branch checked out; a commit there would belong to no branch.
    DetachedHead,
    /// The library could not be written (an unreadable repository, a full disk).
    Failed(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Occupied(path) => write!(
                formatter,
                "the library already uses the path `{}`; nothing was written",
                escaped(path)
            ),
            Self::DetachedHead => formatter.write_str(
                "the library has a detached HEAD; check out a branch first, nothing was written",
            ),
            Self::Failed(reason) => write!(
                formatter,
                "the library could not be written: {}",
                escaped(reason)
            ),
        }
    }
}

impl std::error::Error for WriteError {}
