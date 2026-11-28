//! Why a project's version facts cannot be read.

use std::fmt;

use crate::history::PinError;
use crate::library::{LibraryError, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectVersionsError {
    /// A version pin whose release moved or is gone.
    Pin(PinError),
    /// The library refused a template, or its store failed.
    Library(LibraryError),
}

impl From<PinError> for ProjectVersionsError {
    fn from(error: PinError) -> Self {
        Self::Pin(error)
    }
}

impl From<LibraryError> for ProjectVersionsError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<StoreError> for ProjectVersionsError {
    fn from(error: StoreError) -> Self {
        Self::Library(error.into())
    }
}

impl fmt::Display for ProjectVersionsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pin(error) => error.fmt(formatter),
            Self::Library(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ProjectVersionsError {}
