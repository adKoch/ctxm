//! `ctxm config library [<path>]`.

mod arguments;

use std::path::{Path, PathBuf};

use crate::config;
use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::location::{LibraryLocation, Origin};
use crate::output::Output;
use crate::porcelain;
pub use arguments::ConfigCommand;

pub fn run(
    command: &ConfigCommand,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    match command {
        ConfigCommand::Library { path: Some(path) } => set_library(path, environment),
        ConfigCommand::Library { path: None } => show_library(environment, output),
    }
}

fn set_library(path: &Path, environment: &Environment) -> Result<ExitStatus, CliError> {
    let absolute = absolute(path)?;
    config::write_library(&environment.config_file()?, &absolute)?;
    Ok(ExitStatus::Ok)
}

/// Prints the configured path, or nothing when none is set; the environment is not consulted.
fn show_library(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    if let Some(path) = config::read_library(&environment.config_file()?)? {
        output.line(&printed(path, output))?;
    }
    Ok(ExitStatus::Ok)
}

/// The `library` record (origin `config`) for scripts, the quoted path for people.
fn printed(path: PathBuf, output: &Output) -> String {
    if output.is_porcelain() {
        return porcelain::library(&LibraryLocation {
            path,
            origin: Origin::Config,
        });
    }
    shown(&path)
}

/// A relative path would mean something else from another directory, so the file stores it
/// absolute.
fn absolute(path: &Path) -> Result<PathBuf, CliError> {
    std::path::absolute(path).map_err(|error| CliError::io("resolve", path, &error))
}
