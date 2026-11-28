//! The commands. Each is a thin wiring of an adapter to the core (ADR-002): no merge or
//! library logic lives here.

// catches: a fallible index (`target[0]`) back in the apply, draft or update commands; their
// empty-list invariants are `expect("<why>")` (rust rule 5).
#[cfg_attr(not(test), deny(clippy::indexing_slicing))]
mod apply;
mod config;
mod diff;
#[cfg_attr(not(test), deny(clippy::indexing_slicing))]
mod draft;
mod library;
#[cfg_attr(not(test), deny(clippy::indexing_slicing))]
mod named;
mod resolve;
mod serve;
mod status;
mod template;
mod templates;
mod unapply;
#[cfg_attr(not(test), deny(clippy::indexing_slicing))]
mod update;
mod version;

use ctxm_library_git::GitLibrary;

pub use apply::ApplyArguments;
pub use config::ConfigCommand;
pub use diff::DiffArguments;
pub use draft::DraftCommand;
pub use library::LibraryCommand;
pub use template::TemplateCommand;
pub use unapply::UnapplyArguments;
pub use update::UpdateArguments;

use crate::cli::Command;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::location::{self, LibraryLocation};
use crate::output::Output;
use crate::reviewed_run;

pub fn run(
    command: &Command,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    if let Some(run) = reviewed_run::of(command) {
        output.ensure_open(run)?;
    }
    match command {
        Command::Apply(arguments) => apply::run(arguments, environment, output),
        Command::Templates => templates::list(environment, output),
        Command::Show { template } => templates::show(template, environment, output),
        Command::Status => status::show(environment, output),
        Command::Diff(arguments) => diff::show(arguments, environment, output),
        Command::Update(arguments) => update::run(arguments, environment, output),
        Command::Unapply(arguments) => unapply::run(arguments, environment, output),
        Command::Draft(command) => draft::run(command, environment, output),
        Command::Resolve { file } => resolve::run(file, output),
        Command::Template(command) => template::run(command, environment, output),
        Command::Library(command) => library::run(command, environment, output),
        Command::Serve { port } => serve::run(*port, environment, output),
        Command::Config(command) => config::run(command, environment, output),
        Command::Version => version::print(output),
    }
}

/// Finds the library, says which one, and opens it at its current commit.
fn open_library(environment: &Environment, output: &Output) -> Result<GitLibrary, CliError> {
    let location = location::resolve(environment)?;
    output.announce_library(&location)?;
    ensure_exists(&location)?;
    Ok(GitLibrary::open(&location.path)?)
}

fn ensure_exists(location: &LibraryLocation) -> Result<(), CliError> {
    if location.path.exists() {
        return Ok(());
    }
    Err(CliError::no_library(&location.path))
}
