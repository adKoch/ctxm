//! `Apply? [y/N/d=show diff]`: asked on stderr, answered on stdin, default No (ADR-014 §3).
//! `d` prints the plan's diff, in `ctxm diff`'s format, and asks again; only `y` writes.

use std::io::{IsTerminal, Write};

use ctxm_core::library::escaped;
use ctxm_core::status::{local_diff, Comparison, Current};

use super::reviewed::{ReviewedFile, Sides};
use crate::environment::read_answer;
use crate::error::CliError;
use crate::output::Output;

const QUESTION: &str = "Apply? [y/N/d=show diff] ";

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Yes,
    ShowDiff,
    No,
}

/// Whether the user agreed. Enter, `n`, any other answer and the end of the input are No.
pub fn confirmed(files: &[impl ReviewedFile], output: &Output) -> Result<bool, CliError> {
    let mut input = std::io::stdin().lock();
    let echoed = input.is_terminal();
    loop {
        ask();
        let typed = read_answer(&mut input)?;
        if !echoed {
            end_question_line();
        }
        match answer(typed.as_deref()) {
            Answer::Yes => return Ok(true),
            Answer::No => return Ok(false),
            Answer::ShowDiff => print_diff(files, output)?,
        }
    }
}

/// The question and the abort note are for people, so they go to stderr (with `--porcelain`
/// too); nobody can act on a failure to print them.
fn ask() {
    let mut stderr = std::io::stderr();
    let _ = write!(stderr, "{QUESTION}");
    let _ = stderr.flush();
}

/// A terminal echoes the user's Enter; an answer from a pipe leaves the question's line open.
fn end_question_line() {
    let _ = writeln!(std::io::stderr());
}

pub fn say_aborted() {
    let _ = writeln!(std::io::stderr(), "Aborted: nothing was written.");
}

fn answer(typed: Option<&str>) -> Answer {
    let typed = typed.map(str::trim).unwrap_or_default().to_lowercase();
    match typed.as_str() {
        "y" | "yes" => Answer::Yes,
        "d" => Answer::ShowDiff,
        _ => Answer::No,
    }
}

/// Every file's diff, in the plan's order (`ctxm diff --incoming` prints the same).
pub fn print_diff(files: &[impl ReviewedFile], output: &Output) -> Result<(), CliError> {
    files
        .iter()
        .flat_map(file_diff)
        .try_for_each(|line| output.line(&line))
}

/// What the command changes in one file, from the file before (`a/`, or `/dev/null` for a new
/// file) to what will be written (`b/`, or `/dev/null` for a removed file). A file left as it
/// is has no diff.
fn file_diff(file: &impl ReviewedFile) -> Vec<String> {
    let Some(Sides { before, after }) = file.diffed() else {
        return Vec::new();
    };
    if before.is_none() && after.is_none() {
        return Vec::new();
    }
    let comparison = Comparison {
        path: file.path().to_string(),
        rendered: before.unwrap_or_default().to_vec(),
        current: after.map_or(Current::Missing, |bytes| Current::Bytes(bytes.to_vec())),
    };
    let mut lines = local_diff(&comparison);
    if before.is_none() {
        from_nothing(&mut lines, &escaped(file.path()));
    }
    lines
}

/// A created file had no old side: `ctxm diff` names that `/dev/null`.
fn from_nothing(lines: &mut [String], path: &str) {
    let Some(first) = lines.first_mut() else {
        return;
    };
    let old_name = format!("a/{path}");
    if let Some(rest) = first.strip_prefix(&format!("--- {old_name}")) {
        *first = format!("--- /dev/null{rest}");
    } else if let Some(rest) = first.strip_prefix(&format!("Binary files {old_name}")) {
        *first = format!("Binary files /dev/null{rest}");
    }
}

#[cfg(test)]
mod tests;
