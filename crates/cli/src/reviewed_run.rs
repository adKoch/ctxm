//! The runs whose review must be seen before anything else happens: one that asks about it, and
//! a dry run, whose only result it is. With stdout not open such a run is refused before it
//! plans (`.claude/rules/cli.md` 7). A `--yes <id>` run asks nothing: it follows a dry run whose
//! review was shown (rule 8), so it is none of them.

use crate::cli::Command;
use crate::commands::{TemplateCommand, UpdateArguments};

/// Which review a run's user must see before anything is written, and so what its refusal says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewedRun {
    /// `--dry-run`: the review is all it prints.
    DryRun,
    /// The question after the review; `--yes <id>` after a dry run could replace it.
    Asked,
    /// `update --all`: a question per project, which no `--yes` can answer.
    AskedPerProject,
}

impl ReviewedRun {
    /// What the refusal says, true for this run: why, and the way out that works.
    pub fn refusal(self) -> &'static str {
        match self {
            Self::DryRun => {
                "stdout is not open, so the dry run's review would reach nobody; nothing was \
                 written. Run it again with stdout open (a terminal, a pipe or a file)"
            }
            Self::Asked => {
                "stdout is not open, so the question would ask about a review nobody can see; \
                 nothing was written. Run the command again with stdout open (a terminal, a pipe \
                 or a file), or with `--yes <id>` after a dry run"
            }
            Self::AskedPerProject => {
                "stdout is not open, so each question would ask about a review nobody can see; \
                 nothing was written. Run the command again with stdout open (a terminal, a pipe \
                 or a file)"
            }
        }
    }
}

/// The run `command` makes, when its review must be seen. Every template subcommand is named, so
/// a new one cannot compile without saying whether it asks.
// Over 20 lines for the reason above: one arm per command, no wildcard (clean-code 22).
pub fn of(command: &Command) -> Option<ReviewedRun> {
    match command {
        Command::Apply(arguments) => {
            unless_yes(&arguments.yes, arguments.dry_run, ReviewedRun::Asked)
        }
        Command::Update(arguments) => {
            unless_yes(&arguments.yes, arguments.dry_run, update_asks(arguments))
        }
        Command::Unapply(arguments) => {
            unless_yes(&arguments.yes, arguments.dry_run, ReviewedRun::Asked)
        }
        Command::Template(TemplateCommand::Release(arguments)) => {
            unless_yes(&arguments.yes, arguments.dry_run, ReviewedRun::Asked)
        }
        Command::Template(TemplateCommand::New(_) | TemplateCommand::Add(_)) => None,
        Command::Templates
        | Command::Show { .. }
        | Command::Status
        | Command::Diff(_)
        | Command::Draft(_)
        | Command::Resolve { .. }
        | Command::Library(_)
        | Command::Serve { .. }
        | Command::Config(_)
        | Command::Version => None,
    }
}

/// `update --all` asks once per project, which no `--yes` answers; one template asks once.
fn update_asks(arguments: &UpdateArguments) -> ReviewedRun {
    match arguments.all {
        Some(_) => ReviewedRun::AskedPerProject,
        None => ReviewedRun::Asked,
    }
}

/// A `--yes` run is not one whose review must be seen; otherwise a dry run or the question.
fn unless_yes(yes: &Option<String>, dry_run: bool, asked: ReviewedRun) -> Option<ReviewedRun> {
    match (yes, dry_run) {
        (Some(_), _) => None,
        (None, true) => Some(ReviewedRun::DryRun),
        (None, false) => Some(asked),
    }
}
