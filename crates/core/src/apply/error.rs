//! Why an apply cannot be planned. Each error is named, and nothing is planned after one.

use std::fmt;

use crate::handler::HandlerError;
use crate::history::{HistoryError, ProjectError};
use crate::library::{escaped, LibraryError, StoreError};
use crate::rendering::RenderError;

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// The template is applied already: bringing it up to date is `update`'s job.
    AlreadyApplied(String),
    /// Another template is applied; 0.1 applies one template per project (templates are combined
    /// by joining them, ADR-003).
    OtherTemplateApplied {
        applied: String,
        requested: String,
    },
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
            Self::OtherTemplateApplied { applied, requested } => write!(
                formatter,
                "cannot apply `{}`: this project has template `{}` applied, and a project has one template (join templates to combine them)",
                escaped(requested),
                escaped(applied)
            ),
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
