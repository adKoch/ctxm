//! `ctxm library init` and `ctxm library status`.

mod arguments;

use ctxm_core::library::{library_warnings, Library};
use ctxm_library_git::GitLibrary;

use super::open_library;
use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::location;
use crate::output::Output;
use crate::porcelain;
pub use arguments::LibraryCommand;

pub fn run(
    command: &LibraryCommand,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    match command {
        LibraryCommand::Init => init(environment, output),
        LibraryCommand::Status => status(environment, output),
    }
}

fn init(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let location = location::resolve(environment)?;
    output.announce_library(&location)?;
    GitLibrary::create(&location.path)?;
    if !output.is_porcelain() {
        output.line(&format!("created the library at {}", shown(&location.path)))?;
    }
    Ok(ExitStatus::Ok)
}

/// Prints what the library says about its versions; exit 0 whenever the library was read.
fn status(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let warnings = library_warnings(Library::of(&library))?;
    let lines: Vec<String> = if output.is_porcelain() {
        warnings.iter().map(porcelain::library_warning).collect()
    } else {
        warnings.iter().map(ToString::to_string).collect()
    };
    if lines.is_empty() && !output.is_porcelain() {
        output.line("no warnings")?;
    }
    lines.iter().try_for_each(|line| output.line(line))?;
    Ok(ExitStatus::Ok)
}
