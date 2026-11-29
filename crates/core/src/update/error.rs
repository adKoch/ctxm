//! Why an update cannot be planned. Nothing is planned after an error.

use std::fmt;

use crate::apply::ApplyError;
use crate::handler::HandlerError;
use crate::history::{HistoryError, PinError, ProjectError};
use crate::library::{escaped, LibraryError, OpenCommitError, StoreError};

#[derive(Debug, PartialEq, Eq)]
pub enum UpdateError {
    /// The project has no history of the template: it is applied first.
    NotApplied(String),
    /// A template of the project is pinned to a version whose release moved or is gone: checked
    /// for every template before any moves, so a moved or deleted tag is never followed.
    Pin(PinError),
    /// The library holds no commit with the id an update was asked to pin the template to.
    UnknownCommit { template: String, commit: String },
    /// The commit id is an abbreviation that fits several commits (`OpenCommitError::Ambiguous`);
    /// a store that cannot answer is `Plan`, as everywhere else.
    Commit {
        template: String,
        error: OpenCommitError,
    },
    /// Reading the library, rendering, combining or saving failed as it can in an apply.
    Plan(ApplyError),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotApplied(template) => write!(
                formatter,
                "template `{}` is not applied to this project; use `ctxm apply` first",
                escaped(template)
            ),
            Self::Pin(error) => error.fmt(formatter),
            Self::UnknownCommit { template, commit } => write!(
                formatter,
                "template `{}`: the library holds no commit `{}`; name a commit by its id, never a branch, a tag or a revision",
                escaped(template),
                escaped(commit)
            ),
            Self::Commit { template, error } => {
                write!(formatter, "template `{}`: {error}", escaped(template))
            }
            Self::Plan(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for UpdateError {}

impl From<ApplyError> for UpdateError {
    fn from(error: ApplyError) -> Self {
        Self::Plan(error)
    }
}

impl From<PinError> for UpdateError {
    fn from(error: PinError) -> Self {
        Self::Pin(error)
    }
}

impl From<LibraryError> for UpdateError {
    fn from(error: LibraryError) -> Self {
        Self::Plan(error.into())
    }
}

impl From<StoreError> for UpdateError {
    fn from(error: StoreError) -> Self {
        Self::Plan(error.into())
    }
}

impl From<HandlerError> for UpdateError {
    fn from(error: HandlerError) -> Self {
        Self::Plan(error.into())
    }
}

impl From<ProjectError> for UpdateError {
    fn from(error: ProjectError) -> Self {
        Self::Plan(error.into())
    }
}

impl From<HistoryError> for UpdateError {
    fn from(error: HistoryError) -> Self {
        Self::Plan(error.into())
    }
}
