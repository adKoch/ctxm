//! `ctxm library init`.

use crate::cli::LibraryCommand;
use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::library_init;
use crate::location;
use crate::output::Output;

pub fn run(
    command: &LibraryCommand,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    match command {
        LibraryCommand::Init => init(environment, output),
    }
}

fn init(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let location = location::resolve(environment)?;
    output.announce_library(&location);
    library_init::initialise(&location.path)?;
    if !output.is_porcelain() {
        output.line(&format!("created the library at {}", shown(&location.path)));
    }
    Ok(ExitStatus::Ok)
}
