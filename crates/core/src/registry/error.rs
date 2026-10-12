//! Why a registry file cannot be read.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Not TOML, an unknown key, or a project path that is not absolute; the text is escaped.
    Unreadable(String),
    /// A format version this ctxm does not know.
    UnsupportedVersion(u32),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(message) => write!(formatter, "it is invalid: {message}"),
            Self::UnsupportedVersion(found) => write!(
                formatter,
                "it has format version {found}, which this ctxm cannot read"
            ),
        }
    }
}

impl std::error::Error for RegistryError {}
