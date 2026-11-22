//! The port through which the core writes to the library (ADR-002, ADR-009). It sits next to the
//! read port `LibraryStore`; the git adapter implements both. A release is stored through the
//! versions port (`releases.rs`), which has refusals of its own.

use std::fmt;

use super::author::AuthorPlan;
use super::copy::CopyPlan;
use super::error::LibraryError;
use super::paths::escaped;

/// Stores new templates in the library, changes their descriptions, and stores authored ones.
pub trait LibraryWriter {
    /// Stores the plan's template and fragments (none for a template composed by link,
    /// `compose_link`) as one change of the library, and returns its
    /// identifier (the git adapter: the new commit id). Either everything is stored or nothing:
    /// on an error the library, and whatever the user keeps beside it, is as it was.
    fn store_copy(&self, plan: &CopyPlan) -> Result<String, WriteError>;

    /// Replaces the description of the local template `template` with `description` as one
    /// change, and returns its identifier (REQ-003 §2.3). `read_at` is the library's identifier
    /// when the description was read; a library that has changed since is refused (`Stale`).
    /// The text of `template.toml` is changed by `Manifest::replace_description`, so every other
    /// byte stays. Either everything is stored or nothing.
    fn store_description(
        &self,
        template: &str,
        read_at: &str,
        description: &str,
    ) -> Result<String, WriteError>;

    /// Stores an authored template (`plan_new_template`, `plan_template_edit`) as one change and
    /// returns its identifier (ADR-019 §2): the plan's `template.toml`, its `writes`, and its
    /// `removals` removed. `read_at` is the library's identifier when the plan was made; a
    /// library that has changed since is refused (`Stale`), and so is a file the change would
    /// replace or remove that has changes of the user not committed (`Unsaved`). A plan that
    /// `changes_nothing` writes nothing and returns the current identifier. Either everything is
    /// stored or nothing.
    ///
    /// A library that cannot store one yet answers `Failed`; the git library does (TSK-082).
    fn store_template(&self, plan: &AuthorPlan, read_at: &str) -> Result<String, WriteError> {
        let _ = (plan, read_at);
        Err(WriteError::Failed(
            "this library cannot store an authored template yet".to_string(),
        ))
    }
}

/// Why a plan or a description was not stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// A path of the plan is already in use in the library as it is now, which may be newer than
    /// the library the plan was composed from, or in the user's working tree or staging area.
    Occupied(String),
    /// The library has no branch checked out; a commit there would belong to no branch.
    DetachedHead,
    /// The library is no longer at the identifier the change was read at.
    Stale { read_at: String, current: String },
    /// No local template has this name.
    UnknownTemplate(String),
    /// A file the change would replace has changes of the user that are not committed (in the
    /// working tree or the staging area), which the change would lose.
    Unsaved(String),
    /// The template's `template.toml` cannot be read or changed (`Manifest::replace_description`).
    Template(LibraryError),
    /// The library could not be written (an unreadable repository, a full disk).
    Failed(String),
}

impl fmt::Display for WriteError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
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
            Self::Stale { read_at, current } => write!(
                formatter,
                "the library changed since it was read at `{}` (it is now at `{}`); read it \
                 again, nothing was written",
                escaped(read_at),
                escaped(current)
            ),
            Self::UnknownTemplate(name) => write!(
                formatter,
                "the library has no local template `{}`; nothing was written",
                escaped(name)
            ),
            Self::Unsaved(path) => write!(
                formatter,
                "`{}` has changes in the library that are not committed; commit or discard \
                 them first, nothing was written",
                escaped(path)
            ),
            Self::Template(error) => write!(formatter, "{error}; nothing was written"),
            Self::Failed(reason) => write!(
                formatter,
                "the library could not be written: {}",
                escaped(reason)
            ),
        }
    }
}

impl std::error::Error for WriteError {}
