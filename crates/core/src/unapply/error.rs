//! Why an unapply cannot be planned. Nothing is planned after an error.

use std::fmt;

use crate::apply::ApplyError;
use crate::history::{HistoryError, ProjectError};
use crate::library::escaped;

#[derive(Debug, PartialEq, Eq)]
pub enum UnapplyError {
    /// The project has no history of the template.
    NotApplied(String),
    /// The project has no history: there is no template to take out.
    NothingApplied,
    /// The history lists no such file.
    NotManaged(String),
    /// An update left the file conflicted: the user settles it and runs `ctxm resolve` first.
    Conflicted(String),
    /// The original of a file was asked for, but the apply created the file: it has none.
    NoOriginal(String),
    /// A file of the project could not be read (a symlink, a folder ...).
    Project(ProjectError),
    /// The history is broken (a missing stored copy ...) or refused the result.
    History(HistoryError),
    /// Planning the templates left after one is taken out failed as an update can (reading the
    /// library, rendering, combining).
    Plan(ApplyError),
    /// An own part could not be rendered when no template is left. The lock may keep no default
    /// for a variable the part reads (one from before format 7 keeps none), which a plan with
    /// the library records: the message says so.
    OwnPartUnrendered(ApplyError),
}

impl fmt::Display for UnapplyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotApplied(template) => write!(
                formatter,
                "template `{}` is not applied to this project",
                escaped(template)
            ),
            Self::NothingApplied => formatter.write_str("no template is applied to this project"),
            Self::NotManaged(path) => write!(
                formatter,
                "`{}` is not a file ctxm manages; `ctxm status` lists them",
                escaped(path)
            ),
            Self::Conflicted(path) => write!(
                formatter,
                "`{0}` still has conflicts from an update; settle them and run `ctxm resolve {0}` first",
                escaped(path)
            ),
            Self::NoOriginal(path) => write!(
                formatter,
                "`{0}` has no original to take back: ctxm created it; `ctxm unapply {0}` removes \
                 it if you did not edit it",
                escaped(path)
            ),
            Self::Project(error) => error.fmt(formatter),
            Self::History(error) => error.fmt(formatter),
            Self::Plan(error) => error.fmt(formatter),
            Self::OwnPartUnrendered(error) => write!(formatter, "{error}\n  {OWN_PART_ADVICE}"),
        }
    }
}

/// What to do when an own part cannot be rendered: an update re-plans the project with the
/// library and records the defaults the part reads, or names what is wrong with the part.
const OWN_PART_ADVICE: &str = "the project's own part may read a template default this lock \
    does not keep (a lock written before ctxm 0.8 keeps none): run `ctxm update` first, then \
    unapply again";

impl std::error::Error for UnapplyError {}

impl From<ProjectError> for UnapplyError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl From<HistoryError> for UnapplyError {
    fn from(error: HistoryError) -> Self {
        Self::History(error)
    }
}
