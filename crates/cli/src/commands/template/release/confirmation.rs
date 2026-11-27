//! Whether the release may be stored (ADR-014 §3, `.claude/rules/cli.md` 8 and 9): `--yes` only
//! for the plan a dry run printed, checked before the review is printed; otherwise the question,
//! and after a `y` the plan is made again, so a release tagged while the question waited is never
//! stored over a review that did not show it.

use ctxm_core::library::{escaped, ReleasePlan};

use super::question;
use crate::cli::TemplateReleaseArguments;
use crate::error::CliError;
use crate::output::Output;

/// How the owner confirms one release: `--yes`, as typed, and the command to run again.
pub struct Confirmation<'a> {
    yes: Option<&'a str>,
    /// `ctxm template release <name> <version>`, escaped, for the refusals' advice.
    command: String,
}

impl<'a> Confirmation<'a> {
    pub fn of(arguments: &'a TemplateReleaseArguments) -> Self {
        Self {
            yes: arguments.yes.as_deref(),
            command: format!(
                "ctxm template release {} {}",
                escaped(&arguments.template),
                escaped(&arguments.version)
            ),
        }
    }

    /// `--yes` names this plan, or was not given.
    pub fn check_same_plan(&self, plan: &ReleasePlan) -> Result<(), CliError> {
        match self.yes {
            Some(identifier) if identifier != plan.id() => Err(self.another_plan(identifier)),
            _ => Ok(()),
        }
    }

    fn another_plan(&self, identifier: &str) -> CliError {
        CliError::Failed(format!(
            "the plan is not the one `--yes {}` names: the library changed since the dry run; \
             nothing was written. Run `{} --dry-run` again to review it",
            escaped(identifier),
            self.command
        ))
    }

    /// `--yes` with this plan's identifier agrees already; otherwise the owner is asked, and a
    /// `y` counts only while `plan_again` still gives the reviewed plan.
    pub fn agreed(
        &self,
        plan: &ReleasePlan,
        plan_again: impl Fn() -> Result<ReleasePlan, CliError>,
        output: &Output,
    ) -> Result<bool, CliError> {
        if self.yes.is_some() {
            return Ok(true);
        }
        if !question::confirmed(plan, output)? {
            return Ok(false);
        }
        self.check_unchanged_while_asked(plan, &plan_again()?)?;
        Ok(true)
    }

    fn check_unchanged_while_asked(
        &self,
        reviewed: &ReleasePlan,
        now: &ReleasePlan,
    ) -> Result<(), CliError> {
        if now.id() == reviewed.id() {
            return Ok(());
        }
        Err(CliError::Failed(format!(
            "the library changed while the question was asked; nothing was written. Run `{}` \
             again to review the new plan",
            self.command
        )))
    }
}
