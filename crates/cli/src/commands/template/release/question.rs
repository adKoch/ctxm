//! `Release <name>@<version>? [y/N/d=show diff]`: asked on stderr, answered on stdin, default No
//! (ADR-014 §3, `.claude/rules/cli.md` 9). `d` prints the release's diff and asks again; only `y`
//! or `yes` releases. The answers mean what they mean in an apply's question
//! (`commands/apply/question.rs`); only the question's words and the diff differ.

use std::io::{IsTerminal, Write};

use ctxm_core::library::{escaped, NewRelease, ReleasePlan, ReviewedFile};
use ctxm_core::status::ChangeSides;

use super::review;
use crate::environment::read_answer;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain::file_path;
use crate::style::Style;

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Yes,
    ShowDiff,
    No,
}

/// Whether the owner agreed. Enter, `n`, any other answer and the end of the input are No.
pub fn confirmed(plan: &ReleasePlan, output: &Output) -> Result<bool, CliError> {
    let question = question_for(plan.release());
    let mut input = std::io::stdin().lock();
    let echoed = input.is_terminal();
    loop {
        ask(&question);
        let typed = read_answer(&mut input)?;
        if !echoed {
            end_question_line();
        }
        match answer(typed.as_deref()) {
            Answer::Yes => return Ok(true),
            Answer::No => return Ok(false),
            Answer::ShowDiff => print_diff(plan, output)?,
        }
    }
}

fn question_for(release: &NewRelease) -> String {
    format!(
        "Release {}@{}? [y/N/d=show diff] ",
        escaped(release.template.as_str()),
        release.version
    )
}

/// The question is for people, so it goes to stderr (with `--porcelain` too); nobody can act on
/// a failure to print it.
fn ask(question: &str) {
    let mut stderr = std::io::stderr();
    let _ = write!(stderr, "{question}");
    let _ = stderr.flush();
}

/// A terminal echoes the owner's Enter; an answer from a pipe leaves the question's line open.
fn end_question_line() {
    let _ = writeln!(std::io::stderr());
}

fn answer(typed: Option<&str>) -> Answer {
    let typed = typed.map(str::trim).unwrap_or_default().to_lowercase();
    match typed.as_str() {
        "y" | "yes" => Answer::Yes,
        "d" => Answer::ShowDiff,
        _ => Answer::No,
    }
}

/// Every reviewed file's diff, in the review's order, from the latest version (`a/`, or
/// `/dev/null` for a created file) to the release (`b/`, or `/dev/null` for a removed one), each
/// under its `!! CAN RUN CODE` mark.
fn print_diff(plan: &ReleasePlan, output: &Output) -> Result<(), CliError> {
    let style = output.stdout_style();
    plan.review()
        .iter()
        .flat_map(|file| marked_diff(file, style))
        .try_for_each(|line| output.line(&line))
}

/// The file's mark, then the core's diff of its content. A file whose executable mark alone
/// changes has no diff, and no mark here: the review's line shows both.
fn marked_diff(file: &ReviewedFile, style: Style) -> Vec<String> {
    let diff = ChangeSides {
        path: file_path(&file.file),
        before: file.before.as_ref().map(|state| state.bytes.as_slice()),
        after: file.after.as_ref().map(|state| state.bytes.as_slice()),
    }
    .diff();
    if diff.is_empty() {
        return diff;
    }
    review::file_mark(file, style)
        .into_iter()
        .chain(diff)
        .collect()
}
