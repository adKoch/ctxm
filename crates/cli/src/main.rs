//! The `ctxm` command (ADR-014). `main` only parses, runs and turns the result into an exit code.

// catches: a fallible index (`target[0]`, `text[..n]`) back in the CLI; an invariant that an index
// would assume is `expect("<why>")` or a pattern, so a hostile input cannot panic (rust rule 5).
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]

mod assignment;
mod cli;
mod commands;
mod config;
mod environment;
mod error;
mod exit;
mod location;
mod output;
mod porcelain;
mod registry;
mod reviewed_run;
mod style;

use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::Parser;

use cli::Cli;
use environment::Environment;
use error::CliError;
use exit::ExitStatus;
use output::Output;

fn main() -> ExitCode {
    match Cli::try_parse() {
        Ok(cli) => run(&cli).into(),
        Err(error) => report_usage(&error).into(),
    }
}

fn run(cli: &Cli) -> ExitStatus {
    let environment = Environment::from_process();
    let output = Output::new(cli.porcelain, &environment);
    match execute(cli, &environment, &output) {
        Ok(status) => status,
        Err(error) => {
            output.report_error(&error);
            ExitStatus::Error
        }
    }
}

fn execute(cli: &Cli, environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    if let Some(directory) = &cli.project_directory {
        enter(directory)?;
    }
    commands::run(&cli.command, environment, output)
}

/// `-C <dir>` works as in git: every later path is relative to that directory.
fn enter(directory: &std::path::Path) -> Result<(), CliError> {
    std::env::set_current_dir(directory)
        .map_err(|error| CliError::io("change to", directory, &error))
}

/// `--help` and `--version` succeed; a command line that cannot be understood is an error, exit
/// code 1, because clap's own 2 is the code for conflicts (ADR-014).
fn report_usage(error: &clap::Error) -> ExitStatus {
    let printed = error.print().is_ok();
    match error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion if printed => ExitStatus::Ok,
        _ => ExitStatus::Error,
    }
}
