//! What a command line clap cannot understand says: one line, escaped and cut, as every other
//! refusal (`.claude/rules/cli.md` 5-6). clap repeats the stray argument or value in its own
//! message, so the message is outside text; `--help`, `--version` and the help shown for a
//! missing subcommand are clap's rendering of ctxm's own words.

use std::ffi::OsString;

use clap::error::ErrorKind;

use crate::error::{escaped_cut, CliError};
use crate::exit::ExitStatus;
use crate::output::Output;

mod command_path;

/// The most of clap's statement a refusal shows.
const SHOWN_LENGTH: usize = 300;

/// Prints what clap has to say about `arguments` and gives the exit code: `--help` and
/// `--version` succeed unless they cannot be written; a missing subcommand prints the command's
/// help on stderr and fails; any other command line is refused with exit code 1, because clap's
/// own 2 is the code for conflicts (ADR-014).
pub fn report(error: &clap::Error, arguments: &[OsString], output: &Output) -> ExitStatus {
    match error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => print_answer(error),
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => print_help_instead(error),
        _ => refuse(error, arguments, output),
    }
}

fn print_answer(error: &clap::Error) -> ExitStatus {
    match error.print() {
        Ok(()) => ExitStatus::Ok,
        Err(_) => ExitStatus::Error,
    }
}

/// clap writes this help to stderr: it answers a command line that named no subcommand.
fn print_help_instead(error: &clap::Error) -> ExitStatus {
    let _ = error.print();
    ExitStatus::Error
}

fn refuse(error: &clap::Error, arguments: &[OsString], output: &Output) -> ExitStatus {
    output.report_error(&refusal(error, arguments));
    ExitStatus::Error
}

/// clap's statement of what is wrong, escaped and cut, with the help of the command it is about.
fn refusal(error: &clap::Error, arguments: &[OsString]) -> CliError {
    CliError::NotUnderstood {
        statement: escaped_cut(&statement_of(&error.to_string()), SHOWN_LENGTH),
        help: format!("{} --help", command_path::of(arguments).join(" ")),
    }
}

/// The lines of clap's message before its first blank line (where its tip and usage blocks
/// start), without the `error: ` prefix, joined into one: `; ` between lines, a space after a
/// line that ends in a colon, so a missing argument reads as the end of the sentence naming it.
fn statement_of(message: &str) -> String {
    let message = message.strip_prefix("error: ").unwrap_or(message);
    let lines = message
        .lines()
        .map(str::trim)
        .take_while(|line| !line.is_empty());
    let mut statement = String::new();
    for line in lines {
        statement.push_str(joiner(&statement));
        statement.push_str(line);
    }
    statement
}

fn joiner(before: &str) -> &'static str {
    match before {
        "" => "",
        _ if before.ends_with(':') => " ",
        _ => "; ",
    }
}

#[cfg(test)]
mod tests;
