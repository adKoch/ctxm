//! Why an apply cannot be planned. Each error is named, and nothing is planned after one.

use std::fmt;

use crate::handler::HandlerError;
use crate::history::{HistoryError, PinError, ProjectError};
use crate::library::{escaped, LibraryError, OpenCommitError, StoreError};
use crate::rendering::RenderError;

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// The template is applied already: bringing it up to date is `update`'s job.
    AlreadyApplied(String),
    /// `plan_apply` plans a project's first template; one added to a project's templates is
    /// planned with `plan_applying` (ADR-022 §2).
    NotFirst {
        applied: String,
        requested: String,
    },
    /// The template has no release to apply or draft at (REQ-010 D7): the owner releases it, or
    /// names a commit on purpose.
    NeverReleased(String),
    /// A pin names a commit the library does not hold.
    UnknownCommit(String),
    /// A commit id is an abbreviation that fits several commits.
    Commit(Box<OpenCommitError>),
    /// A template is pinned to a version whose release moved or is gone: it is not read.
    Pin(Box<PinError>),
    Library(LibraryError),
    /// Every fragment that failed to render (ADR-007: reported before anything is written).
    Render(Vec<RenderError>),
    /// A merge type the target's handler does not offer (ADR-011).
    Handler(HandlerError),
    Project(ProjectError),
    /// The history or the write plan refused the result (a target inside `.ctxm/`, two targets
    /// that are one file, a refused project value ...).
    History(HistoryError),
}

impl fmt::Display for ApplyError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyApplied(template) => write!(
                formatter,
                "template `{}` is already applied to this project; use `ctxm update` to bring it up to date",
                escaped(template)
            ),
            Self::NotFirst { applied, requested } => write!(
                formatter,
                "cannot plan `{}` as this project's first template: it has template `{}` applied already",
                escaped(requested),
                escaped(applied)
            ),
            Self::NeverReleased(template) => write!(
                formatter,
                "template `{}` was never released; release it with `ctxm template release` or name a library commit with `--commit <id>`",
                escaped(template)
            ),
            Self::UnknownCommit(commit) => write!(
                formatter,
                "the library holds no commit `{}`; name a commit by its id, never a branch, a tag or a revision",
                escaped(commit)
            ),
            Self::Commit(error) => error.fmt(formatter),
            Self::Pin(error) => error.fmt(formatter),
            Self::Library(error) => error.fmt(formatter),
            Self::Render(errors) => write_render_errors(formatter, errors),
            Self::Handler(error) => error.fmt(formatter),
            Self::Project(error) => error.fmt(formatter),
            Self::History(error) => error.fmt(formatter),
        }
    }
}

fn write_render_errors(formatter: &mut fmt::Formatter<'_>, errors: &[RenderError]) -> fmt::Result {
    formatter.write_str("rendering failed, nothing was planned:")?;
    for error in errors {
        write!(formatter, "\n  {error}")?;
    }
    Ok(())
}

impl std::error::Error for ApplyError {}

impl From<LibraryError> for ApplyError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<PinError> for ApplyError {
    fn from(error: PinError) -> Self {
        Self::Pin(Box::new(error))
    }
}

impl From<StoreError> for ApplyError {
    fn from(error: StoreError) -> Self {
        Self::Library(LibraryError::Store(error))
    }
}

impl From<HandlerError> for ApplyError {
    fn from(error: HandlerError) -> Self {
        Self::Handler(error)
    }
}

impl From<ProjectError> for ApplyError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl From<HistoryError> for ApplyError {
    fn from(error: HistoryError) -> Self {
        Self::History(error)
    }
}
