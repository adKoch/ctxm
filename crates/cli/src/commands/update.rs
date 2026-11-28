//! `ctxm update [--var name=value] [--dry-run | --yes <identifier>]`: moves every template of the
//! project to its latest version, a template never released to the library's current commit
//! (REQ-010 §2.6; D7/Q1 c), as one whole (REQ-009 §2a.4), keeping local edits and marking
//! conflicts (ADR-004, ADR-008, ADR-014). The plan, its pins, its conflicts and its identifier
//! come from `plan_update`; the review and the question are the apply's; the write goes through
//! the project adapter. Exit code 2 when the update leaves conflicts. `--all <template>` repeats
//! the same update for every registered project (`all.rs`).

mod all;
mod moves;
mod outcome;
pub(super) mod planner;
pub(super) mod review;
mod working_tree;

use ctxm_core::history::{AppliedTemplate, WritePlan};
use ctxm_core::update::{UpdatePlan, UpdatedFile};
use ctxm_library_git::GitLibrary;

use super::apply::session::{self, Confirmation, ReviewedPlan};
use super::apply::{question, review::dry_run_hint, LIBRARY_INPUTS};
use super::open_library;
use crate::cli::UpdateArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use moves::Moves;
use outcome::{Finish, Outcome};
use planner::{applied_project, AppliedProject, Planner, Wanted};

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
        moves: Moves::read(arguments)?,
        output,
    };
    Ok(run.update(applied, &[])?.exit_status())
}

/// What `ctxm diff --incoming` shows: the update's plan, made as `ctxm update` makes it.
pub(super) fn incoming(environment: &Environment, output: &Output) -> Result<UpdatePlan, CliError> {
    let applied = applied_project()?;
    let library = open_library(environment, output)?;
    let wanted = Wanted {
        moves: Moves::Every,
        values: &[],
    };
    Planner::new(&library, applied, wanted)?.plan()
}

/// What every project's update in one command shares: the library at one commit, the user's
/// arguments, the output.
struct Run<'a> {
    library: &'a GitLibrary,
    arguments: &'a UpdateArguments,
    moves: Moves,
    output: &'a Output,
}

impl Run<'_> {
    /// Updates the project in the current directory. `notices` are printed after its review,
    /// before the question.
    fn update(&self, applied: AppliedProject, notices: &[String]) -> Result<Outcome, CliError> {
        let wanted = Wanted {
            moves: self.moves.clone(),
            values: &self.arguments.values,
        };
        let session = Session {
            planner: Planner::new(self.library, applied, wanted)?,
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
        self.confirmation().check_same_plan(&plan)?;
        if self.planner.up_to_date(&plan) {
            self.print_up_to_date(&plan)?;
            return Ok(Outcome::of(Finish::UpToDate, &plan));
        }
        self.review_and_write(&plan)
    }

    fn print_up_to_date(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        let target = &plan.history().templates;
        if self.output.is_porcelain() {
            return self.print(&up_to_date_records(plan, target));
        }
        let named = self.planner.moves.among(target);
        self.print(&review::up_to_date(plan, &named))
    }

    /// The apply's steps: review, dry run or question, write, summary.
    fn review_and_write(&self, plan: &UpdatePlan) -> Result<Outcome, CliError> {
        self.print_review(plan)?;
        self.print(self.notices)?;
        if self.arguments.dry_run {
            self.print_dry_run(plan)?;
            return Ok(Outcome::of(Finish::Reviewed, plan));
        }
        let plan_again = || self.planner.plan();
        if !self.confirmation().agreed(plan, plan_again, self.output)? {
            question::say_aborted();
            return Ok(Outcome::of(Finish::Declined, plan));
        }
        session::write(plan)?;
        self.print_written(plan)?;
        Ok(Outcome::of(Finish::Written, plan))
    }

    fn print_review(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        let moves = &self.planner.moves;
        let target = moves.among(&plan.history().templates);
        if self.output.is_porcelain() {
            return self.print(&porcelain::update_plan(plan, &target[0]));
        }
        let review = review::Review {
            pins: review::Pins {
                previous: &moves.among(&self.planner.previous),
                target: &target,
            },
            before: &self.planner.previous,
        };
        self.print(&review::lines(plan, &review, self.output.stdout_style()))
    }

    /// `--all` takes no `--yes`, so it has no hint to give per project.
    fn print_dry_run(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.output.is_porcelain() || self.arguments.all.is_some() {
            return Ok(());
        }
        self.output.line(&dry_run_hint(plan.id()))
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: "update",
            inputs: LIBRARY_INPUTS,
            yes: self.arguments.yes.as_deref(),
        }
    }

    fn print_written(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        let target = &plan.history().templates;
        if self.output.is_porcelain() {
            let records: Vec<String> = target.iter().map(porcelain::applied).collect();
            return self.print(&records);
        }
        let named = self.planner.moves.among(target);
        self.print(&review::written(plan, &named))
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// An `up-to-date` record per template, then a `conflict` record per file still conflicted.
fn up_to_date_records(plan: &UpdatePlan, target: &[AppliedTemplate]) -> Vec<String> {
    let mut records: Vec<String> = target.iter().map(porcelain::up_to_date).collect();
    let conflicted = plan.files().iter().filter(|file| file.conflicted);
    records.extend(conflicted.map(|file| porcelain::conflict(&file.path)));
    records
}

impl ReviewedPlan for UpdatePlan {
    type File = UpdatedFile;

    fn id(&self) -> &str {
        UpdatePlan::id(self)
    }

    fn files(&self) -> &[Self::File] {
        UpdatePlan::files(self)
    }

    fn write_plan(&self) -> &WritePlan {
        UpdatePlan::write_plan(self)
    }
}
