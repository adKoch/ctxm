//! `ctxm update [--var name=value] [--dry-run | --yes <identifier>]`: brings the library's current
//! commit of the project's template into the project, keeping local edits and marking conflicts
//! (ADR-004, ADR-008, ADR-014). The plan, its conflicts and its identifier come from
//! `plan_update`; the review and the question are the apply's; the write goes through the project
//! adapter. Exit code 2 when the update leaves conflicts. `--all <template>` repeats the same
//! update for every registered project (`all.rs`).

mod all;
mod outcome;
mod planner;
mod review;
mod working_tree;

use ctxm_core::history::ProjectFiles;
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::GitLibrary;

use super::apply::{question, review::dry_run_hint};
use super::open_library;
use super::status::project;
use crate::cli::UpdateArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use outcome::{Finish, Outcome};
use planner::{applied_project, check_same_plan, AppliedProject, Planner};

pub fn run(
    arguments: &UpdateArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    if let Some(template) = &arguments.all {
        return all::run(template, arguments, environment, output);
    }
    let applied = applied_project()?;
    let library = open_library(environment, output)?;
    let run = Run {
        library: &library,
        arguments,
        output,
    };
    Ok(run.update(applied, &[])?.exit_status())
}

/// What `ctxm diff --incoming` shows: the update's plan, made as `ctxm update` makes it.
pub(super) fn incoming(environment: &Environment, output: &Output) -> Result<UpdatePlan, CliError> {
    let applied = applied_project()?;
    let library = open_library(environment, output)?;
    Planner::new(&library, applied, &[]).plan()
}

/// What every project's update in one command shares: the library at one commit, the user's
/// arguments, the output.
struct Run<'a> {
    library: &'a GitLibrary,
    arguments: &'a UpdateArguments,
    output: &'a Output,
}

impl Run<'_> {
    /// Updates the project in the current directory. `notices` are printed after its review,
    /// before the question.
    fn update(&self, applied: AppliedProject, notices: &[String]) -> Result<Outcome, CliError> {
        let values = &self.arguments.values;
        let session = Session {
            planner: Planner::new(self.library, applied, values),
            arguments: self.arguments,
            output: self.output,
            notices,
        };
        session.run()
    }
}

/// One project's update: what it plans with, what the user asked for, where it prints.
struct Session<'a> {
    planner: Planner<'a>,
    arguments: &'a UpdateArguments,
    output: &'a Output,
    notices: &'a [String],
}

impl Session<'_> {
    fn run(&self) -> Result<Outcome, CliError> {
        let plan = self.planner.plan()?;
        if let Some(identifier) = &self.arguments.yes {
            check_same_plan(&plan, identifier)?;
        }
        if self.planner.up_to_date(&plan) {
            self.print_up_to_date(&plan)?;
            return Ok(Outcome::of(Finish::UpToDate, &plan));
        }
        self.review_and_write(&plan)
    }

    fn print_up_to_date(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        let target = &self.planner.target;
        if self.output.is_porcelain() {
            let conflicted = plan.files().iter().filter(|file| file.conflicted);
            let paths = conflicted.map(|file| file.path.as_str());
            return self.print(&porcelain::up_to_date(target, paths));
        }
        self.print(&review::up_to_date(plan, target))
    }

    /// The apply's steps: review, dry run or question, write, summary.
    fn review_and_write(&self, plan: &UpdatePlan) -> Result<Outcome, CliError> {
        self.print_review(plan)?;
        self.print(self.notices)?;
        if self.arguments.dry_run {
            self.print_dry_run(plan)?;
            return Ok(Outcome::of(Finish::Reviewed, plan));
        }
        if !self.agreed(plan)? {
            question::say_aborted();
            return Ok(Outcome::of(Finish::Declined, plan));
        }
        write(plan)?;
        self.print_written(plan)?;
        Ok(Outcome::of(Finish::Written, plan))
    }

    fn print_review(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.output.is_porcelain() {
            return self.print(&porcelain::update_plan(plan, &self.planner.target));
        }
        let pins = review::Pins {
            previous: &self.planner.previous,
            target: &self.planner.target,
        };
        self.print(&review::lines(plan, &pins, self.output.stdout_style()))
    }

    /// `--all` takes no `--yes`, so it has no hint to give per project.
    fn print_dry_run(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.output.is_porcelain() || self.arguments.all.is_some() {
            return Ok(());
        }
        self.output.line(&dry_run_hint(plan.id()))
    }

    /// `--yes` with this plan's identifier agrees already; otherwise the user is asked.
    fn agreed(&self, plan: &UpdatePlan) -> Result<bool, CliError> {
        if self.arguments.yes.is_some() {
            return Ok(true);
        }
        if !question::confirmed(plan.files(), self.output)? {
            return Ok(false);
        }
        self.check_unchanged_while_asked(plan)?;
        Ok(true)
    }

    /// The user may edit a file while the question waits; what is written must be what they
    /// reviewed, so the plan is made again and compared.
    fn check_unchanged_while_asked(&self, reviewed: &UpdatePlan) -> Result<(), CliError> {
        if self.planner.plan()?.id() == reviewed.id() {
            return Ok(());
        }
        Err(CliError::Failed(
            "the project changed while the question was asked; nothing was written. Run `ctxm \
             update` again to review the new plan"
                .to_string(),
        ))
    }

    fn print_written(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        let target = &self.planner.target;
        if self.output.is_porcelain() {
            return self.output.line(&porcelain::applied(target));
        }
        self.print(&review::written(plan, target))
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

fn write(plan: &UpdatePlan) -> Result<(), CliError> {
    let mut project = project();
    project
        .write_all(plan.write_plan())
        .map_err(|error| CliError::Failed(error.to_string()))
}
