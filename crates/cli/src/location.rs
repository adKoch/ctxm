//! Where the library is: environment, then config file, then the default (ADR-014).

use std::path::PathBuf;

use crate::config;
use crate::environment::Environment;
use crate::error::CliError;

/// Which of the three sources named the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Environment,
    Config,
    Default,
}

impl Origin {
    /// The words used in messages and in the porcelain `library` line.
    pub fn label(self) -> &'static str {
        match self {
            Self::Environment => "environment",
            Self::Config => "config",
            Self::Default => "default",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryLocation {
    pub path: PathBuf,
    pub origin: Origin,
}

impl LibraryLocation {
    fn new(path: PathBuf, origin: Origin) -> Self {
        Self { path, origin }
    }
}

pub fn resolve(environment: &Environment) -> Result<LibraryLocation, CliError> {
    if let Some(path) = &environment.library {
        return Ok(LibraryLocation::new(path.clone(), Origin::Environment));
    }
    if let Some(path) = config::read_library(&environment.config_file()?)? {
        return Ok(LibraryLocation::new(path, Origin::Config));
    }
    Ok(LibraryLocation::new(
        environment.default_library()?,
        Origin::Default,
    ))
}

#[cfg(test)]
mod tests;
