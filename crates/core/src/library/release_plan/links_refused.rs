//! Why the links without a version of a `template.toml` cannot be written as versions: the only
//! refusals writing them gives, so a caller that is no release plan (the library's status) can
//! answer each one, and a release plan gets each as its own.

use super::ReleasePlanError;
use crate::library::{LibraryError, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LinksRefused {
    /// The text or a linked template could not be read, or the store failed.
    Library(LibraryError),
    /// `ReleasePlanError::UnreleasedLink`.
    Unreleased { template: String, linked: String },
    /// `ReleasePlanError::LinksUnwritable`.
    Unwritable { template: String },
}

impl From<LibraryError> for LinksRefused {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<StoreError> for LinksRefused {
    fn from(error: StoreError) -> Self {
        Self::Library(LibraryError::Store(error))
    }
}

impl From<LinksRefused> for ReleasePlanError {
    fn from(refused: LinksRefused) -> Self {
        match refused {
            LinksRefused::Library(error) => Self::Library(error),
            LinksRefused::Unreleased { template, linked } => {
                Self::UnreleasedLink { template, linked }
            }
            LinksRefused::Unwritable { template } => Self::LinksUnwritable { template },
        }
    }
}
