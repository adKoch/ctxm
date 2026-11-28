//! The steps after the review that every command changing files shares (ADR-008, ADR-014 §3):
//! `--yes` runs only the plan a dry run printed; otherwise the question, and after a `y` the plan
//! is made again, so a file edited while the question waited is never overwritten unseen; then
//! the write, all or nothing, through the project adapter.

use ctxm_core::apply::ApplyPlan;
use ctxm_core::history::{ProjectFiles, WritePlan};
use ctxm_core::library::ReleasePlan;

use super::reviewed::ReviewedFile;
use super::{question, review};
use crate::commands::status::project;
use crate::error::{escaped_cut, CliError};
use crate::exit::ExitStatus;
use crate::output::Output;

/// Plan identifiers are short hex; a longer `--yes` is cut so a hostile one cannot flood a refusal.
const SHOWN_IDENTIFIER_LENGTH: usize = 64;

/// A plan with the identifier a dry run prints and `--yes` names.
pub trait Identified {
    fn id(&self) -> &str;
}

/// What the shared steps need of a plan, whichever command made it.
pub trait ReviewedPlan: Identified {
    type File: ReviewedFile;
    fn files(&self) -> &[Self::File];
    fn write_plan(&self) -> &WritePlan;
}

impl Identified for ApplyPlan {
    fn id(&self) -> &str {
        ApplyPlan::id(self)
    }
}

impl ReviewedPlan for ApplyPlan {
    type File = ctxm_core::apply::PlannedFile;

    fn files(&self) -> &[Self::File] {
        ApplyPlan::files(self)
    }

    fn write_plan(&self) -> &WritePlan {
        ApplyPlan::write_plan(self)
    }
}

impl Identified for ReleasePlan {
    fn id(&self) -> &str {
        ReleasePlan::id(self)
    }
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
            escaped_cut(identifier, SHOWN_IDENTIFIER_LENGTH),
            self.inputs,
            self.command
        ))
    }

    /// `agreed_when_asked`, with the question every apply-like command asks about its files.
    pub fn agreed<P: ReviewedPlan>(
        &self,
        plan: &P,
        plan_again: impl Fn() -> Result<P, CliError>,
        output: &Output,
    ) -> Result<bool, CliError> {
        let ask = || question::confirmed(plan.files(), output);
        self.agreed_when_asked(plan, plan_again, ask)
    }

    /// `--yes` with this plan's identifier agrees already; otherwise `ask` asks the user, and a
    /// `y` counts only while `plan_again` still gives the reviewed plan.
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
        Err(CliError::Failed(format!(
            "{} changed while the question was asked; nothing was written. Run `{}` again to \
             review the new plan",
            self.changed_while_asked, self.command
        )))
    }
}

/// Writes the plan's files and history all or nothing; a `ProjectError` says whether anything
/// was left changed.
pub fn write(plan: &impl ReviewedPlan) -> Result<(), CliError> {
    let mut project = project();
    project
        .write_all(plan.write_plan())
        .map_err(|error| CliError::Failed(error.to_string()))
}

/// After the review of a dry run: how to write exactly this plan (for people only).
pub fn print_dry_run(plan: &impl ReviewedPlan, output: &Output) -> Result<ExitStatus, CliError> {
    if !output.is_porcelain() {
        output.line(&review::dry_run_hint(plan.id()))?;
    }
    Ok(ExitStatus::Ok)
}
