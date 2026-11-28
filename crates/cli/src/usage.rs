//! What a command line clap cannot understand says: one line, escaped and cut, as every other
//! refusal (`.claude/rules/cli.md` 5-6). clap repeats the stray argument or value in its own
//! message, so the message is outside text; `--help` and `--version` are clap's own words.

use std::io::Write;

use clap::error::ErrorKind;

use crate::error::escaped_cut;
use crate::exit::ExitStatus;

/// The most of clap's message a refusal shows.
const SHOWN_LENGTH: usize = 200;

/// Prints what clap has to say and gives the exit code: `--help` and `--version` succeed unless
/// they cannot be written; a command line that cannot be understood is an error, exit code 1,
/// because clap's own 2 is the code for conflicts (ADR-014).
pub fn report(error: &clap::Error) -> ExitStatus {
    match error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => printed(error),
        _ => refused(error),
    }
}

fn printed(error: &clap::Error) -> ExitStatus {
    match error.print() {
        Ok(()) => ExitStatus::Ok,
        Err(_) => ExitStatus::Error,
    }
}

fn refused(error: &clap::Error) -> ExitStatus {
    let _ = writeln!(std::io::stderr(), "{}", one_line(error));
    ExitStatus::Error
}

/// `error: <what clap found wrong>; see `ctxm --help``, from the first line of clap's message.
fn one_line(error: &clap::Error) -> String {
    let message = error.to_string();
    let first = message.lines().next().unwrap_or_default();
    let reason = first.strip_prefix("error: ").unwrap_or(first);
    format!(
        "error: {}; see `ctxm --help`",
        escaped_cut(reason, SHOWN_LENGTH)
    )
}

#[cfg(test)]
mod tests;
