//! The commands. Each is a thin wiring of an adapter to the core (ADR-002): no merge or
//! library logic lives here.

mod apply;
mod config;
mod diff;
mod draft;
mod library;
mod resolve;
mod serve;
mod status;
mod template;
mod templates;
mod unapply;
mod update;
mod version;

use ctxm_library_git::GitLibrary;

pub use draft::DraftCommand;

use crate::cli::{Command, TemplateCommand};
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::location::{self, LibraryLocation};
use crate::output::Output;

pub fn run(
    command: &Command,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    if shows_a_review_to_be_seen(command) {
        output.ensure_open()?;
    }
    match command {
        Command::Apply(arguments) => apply::run(arguments, environment, output),
        Command::Templates => templates::list(environment, output),
        Command::Show { template } => templates::show(template, environment, output),
        Command::Status => status::show(output),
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

/// A run whose review must be seen: it asks about it, or as a dry run it is its only result. With
/// stdout closed such a run refuses before planning (`.claude/rules/cli.md` 7). A `--yes <id>` run
/// follows a dry run whose review was shown (rule 8), so it goes on. Every template subcommand is
/// named, so a new one cannot compile without saying whether it asks.
fn shows_a_review_to_be_seen(command: &Command) -> bool {
    match command {
        Command::Apply(arguments) => arguments.yes.is_none(),
        Command::Update(arguments) => arguments.yes.is_none(),
        Command::Unapply(arguments) => arguments.yes.is_none(),
        Command::Template(TemplateCommand::New(_) | TemplateCommand::Add(_)) => false,
        Command::Templates
        | Command::Show { .. }
        | Command::Status
        | Command::Diff(_)
        | Command::Draft(_)
        | Command::Resolve { .. }
        | Command::Library(_)
        | Command::Serve { .. }
        | Command::Config(_)
        | Command::Version => false,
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
