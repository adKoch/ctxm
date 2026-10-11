//! Why a copy cannot be composed. Names are printed escaped (ADR-008).

use std::fmt;

use crate::library::paths::escaped;
use crate::library::{LibraryError, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyError {
    /// The sources are broken or missing, or the new name is not canonical.
    Library(LibraryError),
    NoSources,
    /// The same source twice: it would be recorded twice and copied once.
    DuplicateSource(String),
    /// A template of the new name already exists.
    TemplateExists(String),
    /// A copied fragment would land on a path the library already uses (a file or a folder, or a
    /// file standing where a folder is needed).
    FragmentExists(String),
    /// A directory fragment without a single file: there is nothing to copy.
    NothingToCopy(String),
}

impl From<LibraryError> for CopyError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<StoreError> for CopyError {
    fn from(error: StoreError) -> Self {
        Self::Library(LibraryError::Store(error))
    }
}

impl fmt::Display for CopyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(error) => error.fmt(formatter),
            Self::NoSources => formatter.write_str("a copy needs at least one source template"),
            Self::DuplicateSource(name) => {
                write!(
                    formatter,
                    "source template `{}` is listed twice",
                    escaped(name)
                )
            }
            Self::TemplateExists(name) => {
                write!(formatter, "template `{}` already exists", escaped(name))
            }
            Self::FragmentExists(path) => write!(
                formatter,
                "the library already uses the fragment path `{}`",
                escaped(path)
            ),
            Self::NothingToCopy(path) => write!(
                formatter,
                "the directory fragment `{}` holds no file to copy",
                escaped(path)
            ),
        }
    }
}

impl std::error::Error for CopyError {}
