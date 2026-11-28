//! `Apply? [y/N/d=show diff]`: the question of `apply`, `update` and `unapply`, asked through the
//! shared loop (`commands/confirmation.rs`). `d` prints the plan's diff and asks again.

use ctxm_core::status::ChangeSides;

use super::reviewed::{ReviewedFile, Sides};
use crate::commands::confirmation::asked;
use crate::error::CliError;
use crate::output::Output;

const QUESTION: &str = "Apply? [y/N/d=show diff] ";

/// Whether the user agreed to what `files` change.
pub fn confirmed(files: &[impl ReviewedFile], output: &Output) -> Result<bool, CliError> {
    asked(QUESTION, || print_diff(files, output))
}

/// Every file's diff, in the plan's order (`ctxm diff --incoming` prints the same).
pub fn print_diff(files: &[impl ReviewedFile], output: &Output) -> Result<(), CliError> {
    files
        .iter()
        .flat_map(file_diff)
        .try_for_each(|line| output.line(&line))
}

/// What the command changes in one file, from the file before (`a/`, or `/dev/null` for a new
/// file) to what will be written (`b/`, or `/dev/null` for a removed file): the core's
/// `ChangeSides`, which the API's reviews use too. A file left as it is has no diff.
fn file_diff(file: &impl ReviewedFile) -> Vec<String> {
    let Some(Sides { before, after }) = file.diffed() else {
        return Vec::new();
    };
    let path = file.path();
    ChangeSides {
        path,
        before,
        after,
    }
    .diff()
}

#[cfg(test)]
mod tests;
