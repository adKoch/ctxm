//! Why a file cannot be marked resolved. Nothing is planned after an error. Paths may come from
//! the command line or a cloned lock, so they are printed escaped.

use std::fmt;

use super::markers::Marker;
use crate::history::{HistoryError, ProjectError};
use crate::library::escaped;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// The project has no `.ctxm/ctxm.lock`.
    NotManaged,
    /// The lock does not list the path.
    NotListed(String),
    /// The lock lists the file, but not as conflicted.
    NotConflicted(String),
    /// The file still holds a conflict marker ctxm wrote.
    MarkersLeft { path: String, marker: Marker },
    /// The file cannot be checked for markers: a symlink (never followed), a folder, or a failed
    /// read. The error names the path.
    Unreadable(ProjectError),
    /// The lock cannot be read, or the new one cannot be composed.
    History(HistoryError),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotManaged => write!(
                formatter,
                "this project is not managed by ctxm: it has no .ctxm/ctxm.lock"
            ),
            Self::NotListed(path) => write!(
                formatter,
                "`{}` is not a file ctxm manages in this project",
                escaped(path)
            ),
            Self::NotConflicted(path) => write!(
                formatter,
                "`{}` is not conflicted; there is nothing to resolve",
                escaped(path)
            ),
            Self::MarkersLeft { path, marker } => write!(
                formatter,
                "`{}` still holds the conflict marker `{}` on line {}; fix the conflict and \
                 remove its markers, then run `ctxm resolve` again",
                escaped(path),
                marker.text,
                marker.line
            ),
            Self::Unreadable(error) => {
                write!(formatter, "cannot check for conflict markers: {error}")
            }
            Self::History(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ResolveError {}

impl From<HistoryError> for ResolveError {
    fn from(error: HistoryError) -> Self {
        Self::History(error)
    }
}
