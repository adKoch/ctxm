//! How every command that writes gets the user's agreement (ADR-008, ADR-014 §3): `--yes` runs
//! only the plan a dry run printed; otherwise a question on stderr, answered on stdin, default
//! No, and after a `y` the plan is made again, so what changed while the question waited is never
//! written unseen. `apply`, `update`, `unapply` and `template release` share it.

use std::io::{IsTerminal, Write};

use ctxm_core::library::escaped_within;

use crate::environment::read_answer;
use crate::error::CliError;
use crate::output::Output;

/// Plan identifiers are short hex; a longer `--yes` is cut so a hostile one cannot flood a refusal.
const SHOWN_IDENTIFIER_LENGTH: usize = 64;

/// What a command that changes the project calls it in a refusal; `template release` changes the
/// library and says so.
pub const THE_PROJECT: &str = "the project";

/// A plan with the identifier a dry run prints and `--yes` names.
pub trait Identified {
    fn id(&self) -> &str;
}

/// How one command asks: its command line and `--yes`, as the user typed them.
pub struct Confirmation<'a> {
    /// `ctxm apply`, `ctxm update` or `ctxm template release <name> <version>` (escaped), named
    /// in the advice to run it again.
    pub command: String,
    /// What can change the plan between a dry run and `--yes`, named when it changed.
    pub inputs: &'static str,
    /// What can change the plan while the question waits, named when it changed.
    pub changed_while_asked: &'static str,
    pub yes: Option<&'a str>,
}

impl Confirmation<'_> {
    /// `--yes` names this plan, or was not given. Checked before the review is printed.
    pub fn check_same_plan(&self, plan: &impl Identified) -> Result<(), CliError> {
        match self.yes {
            Some(identifier) if identifier != plan.id() => Err(self.another_plan(identifier)),
            _ => Ok(()),
        }
    }

    fn another_plan(&self, identifier: &str) -> CliError {
        CliError::Failed(format!(
            "the plan is not the one `--yes {}` names: {} changed since the dry run; nothing was \
             written. Run `{} --dry-run` again to review it",
            shown_identifier(identifier),
            self.inputs,
            self.command
        ))
    }

    /// `--yes` with this plan's identifier agrees already; otherwise `ask` asks the user, and a
    /// `y` counts only while `plan_again` still gives the reviewed plan. `apply/session.rs` adds
    /// `agreed`, the question about the plan's files, on top of this.
    pub fn agreed_when_asked<P: Identified>(
        &self,
        plan: &P,
        plan_again: impl Fn() -> Result<P, CliError>,
        ask: impl Fn() -> Result<bool, CliError>,
    ) -> Result<bool, CliError> {
        if self.yes.is_some() {
            return Ok(true);
        }
        if !ask()? {
            return Ok(false);
        }
        self.check_unchanged_while_asked(plan, &plan_again()?)?;
        Ok(true)
    }

    fn check_unchanged_while_asked(
        &self,
        reviewed: &impl Identified,
        now: &impl Identified,
    ) -> Result<(), CliError> {
        if now.id() == reviewed.id() {
            return Ok(());
        }
        Err(refuse_changed_plan(self.changed_while_asked, &self.command))
    }
}

/// A `--yes` identifier as every refusal echoes it: escaped and cut.
pub fn shown_identifier(identifier: &str) -> String {
    escaped_within(identifier, SHOWN_IDENTIFIER_LENGTH)
}

/// `what` changed while the question waited, so the plan the user agreed to is gone.
pub fn refuse_changed_plan(what: &str, command: &str) -> CliError {
    CliError::Failed(format!(
        "{what} changed while the question was asked; nothing was written. Run `{command}` again \
         to review the new plan"
    ))
}

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Yes,
    ShowDiff,
    No,
}

/// Whether the user agreed to `question`; `show_diff` prints the diff when it is asked for. Enter,
/// `n`, any other answer and the end of the input are No. Every command that writes asks through
/// this loop.
pub fn asked(
    question: &str,
    show_diff: impl Fn() -> Result<(), CliError>,
) -> Result<bool, CliError> {
    let mut input = std::io::stdin().lock();
    let echoed = input.is_terminal();
    loop {
        ask(question);
        let typed = read_answer(&mut input)?;
        if !echoed {
            end_question_line();
        }
        match answer(typed.as_deref()) {
            Answer::Yes => return Ok(true),
            Answer::No => return Ok(false),
            Answer::ShowDiff => show_diff()?,
        }
    }
}

/// The question is for people, so it goes to stderr (with `--porcelain` too); nobody can act on a
/// failure to print it.
fn ask(question: &str) {
    let mut stderr = std::io::stderr();
    let _ = write!(stderr, "{question}");
    let _ = stderr.flush();
}

/// A terminal echoes the user's Enter; an answer from a pipe leaves the question's line open.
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

/// What every command says when the user did not agree.
pub fn say_aborted(output: &Output) {
    output.note("Aborted: nothing was written.");
}

#[cfg(test)]
mod tests;
