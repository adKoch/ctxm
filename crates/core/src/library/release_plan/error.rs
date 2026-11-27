//! Why a release cannot be planned. Each refusal prints as one line that ends saying nothing was
//! written, names escaped (ADR-008), so a front end prints it as it is.

use std::fmt;

use crate::library::paths::escaped;
use crate::library::releases::already_released;
use crate::library::version::{Version, VersionError};
use crate::library::{LibraryError, StoreError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleasePlanError {
    /// The version is not one (`Version::parse`).
    Version(VersionError),
    /// The name is refused, no local template has it, the released template does not flatten,
    /// or the store failed.
    Library(LibraryError),
    /// The template has this version, and a released version never changes (REQ-010 §3).
    AlreadyReleased { template: String, version: Version },
    /// The template has a version that reads as this one: equal numbers, a missing third
    /// counting as 0, and suffixes equal but for case (`2.1-A` beside `2.1-a`, `2.1.0` beside
    /// `2.1`).
    ReadsAsReleased {
        template: String,
        version: Version,
        released: Version,
    },
    /// The template links `linked` without a version, and `linked` was never released, so the
    /// released text has no version to write (D6).
    UnreleasedLink { template: String, linked: String },
    /// The template's links without a version could not be written as their versions with
    /// every other byte of its `template.toml` kept: the edited text is read back and compared.
    LinksUnwritable { template: String },
    /// Nothing changed since the latest version (REQ-010 §3, A1.5).
    NothingChanged { template: String, latest: Version },
}

impl From<VersionError> for ReleasePlanError {
    fn from(error: VersionError) -> Self {
        Self::Version(error)
    }
}

impl From<LibraryError> for ReleasePlanError {
    fn from(error: LibraryError) -> Self {
        Self::Library(error)
    }
}

impl From<StoreError> for ReleasePlanError {
    fn from(error: StoreError) -> Self {
        Self::Library(LibraryError::Store(error))
    }
}

impl fmt::Display for ReleasePlanError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(error) => write!(formatter, "{error}; nothing was written"),
            Self::Library(error) => write!(formatter, "{error}; nothing was written"),
            Self::AlreadyReleased { template, version } => {
                already_released(formatter, template, version)
            }
            Self::ReadsAsReleased {
                template,
                version,
                released,
            } => write!(
                formatter,
                "`{name}@{version}` reads as the released `{name}@{released}`; release another \
                 version, nothing was written",
                name = escaped(template)
            ),
            Self::UnreleasedLink { template, linked } => write!(
                formatter,
                "`{}` links `{linked}` without a version, and `{linked}` was never released; \
                 release `{linked}` first or link one of its versions, nothing was written",
                escaped(template),
                linked = escaped(linked)
            ),
            Self::LinksUnwritable { template } => write!(
                formatter,
                "`{}`'s links without a version could not be written as their versions with the \
                 rest of its `template.toml` kept; link each one at a version, nothing was written",
                escaped(template)
            ),
            Self::NothingChanged { template, latest } => write!(
                formatter,
                "`{name}` has not changed since `{name}@{latest}`, so there is nothing to \
                 release; nothing was written",
                name = escaped(template)
            ),
        }
    }
}

impl std::error::Error for ReleasePlanError {}
