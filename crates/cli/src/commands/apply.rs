//! `ctxm apply [<template>[@<version>]] [--commit <id>] [--var name=value]`: plans the apply in
//! the core, at the template's latest version, a version or a commit (REQ-010 A1.3, A1.4), shows
//! the review, asks, and writes the files and the history all or nothing (ADR-008, ADR-014 §3).
//! The CLI decides nothing about content: the plan, its identifier and its code-running marks
//! come from `plan_applying_to` (`planner.rs`), the write goes through the project adapter. A
//! template added to a project's templates is planned as an update of the whole (ADR-022 §2), so
//! it can leave conflicts (exit code 2, as an update); so is the project's draft, applied when no
//! template is named (`drafted`, REQ-009 §2.6). A written apply registers the project for `ctxm
//! update --all` (ADR-004 decision 7).

mod added;
mod applied;
mod arguments;
mod drafted;
mod planner;
pub(super) mod question;
pub(super) mod review;
pub(super) mod reviewed;
pub(super) mod session;

use ctxm_core::apply::Applying;
use ctxm_core::rendering::ProjectBuiltins;

use applied::AppliedPlan;

use super::clashes;
use super::confirmation::{say_aborted, Confirmation, THE_PROJECT};
use super::named::Named;
use super::open_library;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use crate::registry::Registration;
pub use arguments::ApplyArguments;
use planner::Planner;
use session::print_dry_run;

/// Where the template comes from: the `local/` section of the library (ADR-005). The one name
/// `apply` and `draft` use.
pub(super) const SOURCE: &str = "local";

/// The command line every apply names in its refusals.
pub(super) const COMMAND: &str = "ctxm apply";

/// What can change an apply's or an update's plan between a dry run and `--yes`.
pub(super) const LIBRARY_INPUTS: &str = "the library, the project's files or the values";

pub fn run(
    arguments: &ApplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let Some(template) = &arguments.template else {
        return drafted::run(arguments, environment, output);
    };
    let named = Named::read(template, &arguments.presets, arguments.commit.as_deref())?;
    let library = open_library(environment, output)?;
    let planner = Planner::new(&library, named, arguments);
    let session = Session {
        planner: &planner,
        environment,
        output,
    };
    match planner.plan()? {
        Applying::First(plan) => session.run(&plan, || planner.first()),
        Applying::Added(plan) => session.run(&plan, || planner.added()),
    }
}

/// One apply: what it plans with, where it registers the project, where it prints.
struct Session<'a> {
    planner: &'a Planner<'a>,
    environment: &'a Environment,
    output: &'a Output,
}

impl Session<'_> {
    /// The review, then the dry run or the question, the write and the summary; `plan_again`
    /// makes the plan again after a `y`.
    fn run<P: AppliedPlan>(
        &self,
        plan: &P,
        plan_again: impl Fn() -> Result<P, CliError>,
    ) -> Result<ExitStatus, CliError> {
        let arguments = self.planner.arguments;
        let confirmation = self.confirmation();
        confirmation.check_same_plan(plan)?;
        let applied = plan.applied(&self.planner.named.instance);
        clashes::note_unread(plan.clashes(), self.output);
        self.print(&plan.review(applied, self.output))?;
        if arguments.dry_run {
            return print_dry_run(plan, self.output);
        }
        let registration = Registration::prepare(&applied.name, self.environment)?;
        if !confirmation.agreed(plan, plan_again, self.output)? {
            say_aborted(self.output);
            return Ok(ExitStatus::Aborted);
        }
        self.write(plan, registration)
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: COMMAND.to_string(),
            changed_while_asked: THE_PROJECT,
            inputs: LIBRARY_INPUTS,
            yes: self.planner.arguments.yes.as_deref(),
        }
    }

    /// Writes the plan, registers the project and says what was written.
    fn write(
        &self,
        plan: &impl AppliedPlan,
        registration: Registration,
    ) -> Result<ExitStatus, CliError> {
        session::write(plan)?;
        // The files are written: that is reported even when the registry cannot be saved.
        let registered = registration.record(self.output);
        self.print_written(plan)?;
        registered?;
        Ok(plan.written_status())
    }

    fn print_written(&self, plan: &impl AppliedPlan) -> Result<(), CliError> {
        let applied = plan.applied(&self.planner.named.instance);
        if self.output.is_porcelain() {
            return self.output.line(&porcelain::applied(applied));
        }
        self.print(&plan.written(applied))
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// `project.name` and `project.path`: the project folder (after `-C`) and its name.
pub(super) fn project_builtins() -> Result<ProjectBuiltins, CliError> {
    let folder = std::env::current_dir()
        .map_err(|error| CliError::Failed(format!("cannot find the project folder: {error}")))?;
    Ok(ProjectBuiltins::of_folder(&folder))
}
