//! `ctxm version`: the line `ctxm --version` prints, rendered by clap so the two never differ.

use clap::CommandFactory;

use crate::cli::Cli;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn print(output: &Output) -> Result<ExitStatus, CliError> {
    let version = Cli::command().render_version();
    output.line(version.trim_end_matches('\n'))?;
    Ok(ExitStatus::Ok)
}
