//! How each project's turn ended, and the summary `update --all` prints last: one line (or
//! `outcome` record) per registered project, and the exit code of the whole run.

use ctxm_core::library::escaped;

use crate::commands::update::outcome::{Finish, Outcome};
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Updated,
    UpToDate,
    /// `--dry-run`: its review was shown.
    Reviewed,
    Declined,
    /// Written (or up to date) with files left conflicted: the run stops here.
    Conflicts,
    /// The folder no longer exists: flagged and skipped.
    Missing,
    /// No `.ctxm/ctxm.lock`: flagged and skipped.
    NotManaged,
    /// Its history names another template, or none: flagged and skipped.
    NotUsing,
    /// An error, reported as `ctxm update` reports it: the run stops here.
    Failed,
    /// Not reached: an earlier project stopped the run.
    NotDone,
}

impl Ending {
    /// The project's update as `ctxm update` ended it; conflicts left on disk stop the run, as
    /// they make `ctxm update` exit 2.
    pub fn after(outcome: Outcome) -> Self {
        match outcome.exit_status() {
            ExitStatus::Conflicts => Self::Conflicts,
            _ => match outcome.finish {
                Finish::UpToDate => Self::UpToDate,
                Finish::Reviewed => Self::Reviewed,
                Finish::Declined => Self::Declined,
                Finish::Written => Self::Updated,
            },
        }
    }

    pub fn stops(self) -> bool {
        matches!(self, Self::Conflicts | Self::Failed)
    }

    /// The fixed word of the summary line and the `outcome` record.
    pub fn word(self) -> &'static str {
        match self {
            Self::Updated => "updated",
            Self::UpToDate => "up-to-date",
            Self::Reviewed => "reviewed",
            Self::Declined => "declined",
            Self::Conflicts => "conflicts",
            Self::Missing => "missing",
            Self::NotManaged => "not-managed",
            Self::NotUsing => "not-using",
            Self::Failed => "failed",
            Self::NotDone => "not-done",
        }
    }

    /// Why a flagged project was skipped, for people.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Missing => "the folder no longer exists",
            Self::NotManaged => "it is not managed by ctxm: it has no .ctxm/ctxm.lock",
            Self::NotUsing => "its history no longer names this template",
            _ => "it was not reached",
        }
    }
}

pub struct Summary {
    template: String,
    dry_run: bool,
    projects: Vec<(String, Ending)>,
}

impl Summary {
    pub fn new(template: &str, dry_run: bool) -> Self {
        Self {
            template: template.to_string(),
            dry_run,
            projects: Vec::new(),
        }
    }

    pub fn add(&mut self, path: &str, ending: Ending) {
        self.projects.push((path.to_string(), ending));
    }

    pub fn print(&self, output: &Output) -> Result<(), CliError> {
        let lines = if output.is_porcelain() {
            self.records()
        } else {
            self.lines()
        };
        lines.iter().try_for_each(|line| output.line(line))
    }

    fn records(&self) -> Vec<String> {
        let projects = self.projects.iter();
        projects
            .map(|(path, ending)| porcelain::outcome(path, ending.word()))
            .collect()
    }

    fn lines(&self) -> Vec<String> {
        let template = escaped(&self.template);
        if self.projects.is_empty() {
            return vec![format!(
                "No project on this machine is registered for template {template}: nothing to update."
            )];
        }
        let mut lines = vec![
            String::new(),
            format!("Summary of update --all {template}:"),
        ];
        let projects = self.projects.iter();
        lines.extend(
            projects.map(|(path, ending)| format!("  {:<12} {}", ending.word(), escaped(path))),
        );
        if self.dry_run {
            lines.push("Dry run: nothing was written.".to_string());
        }
        lines
    }

    /// 1 after a failure, 2 when stopped at conflicts, 3 when a project was declined, else 0.
    pub fn exit_status(&self) -> ExitStatus {
        let ended = |wanted| self.projects.iter().any(|(_, ending)| *ending == wanted);
        if ended(Ending::Failed) {
            ExitStatus::Error
        } else if ended(Ending::Conflicts) {
            ExitStatus::Conflicts
        } else if ended(Ending::Declined) {
            ExitStatus::Aborted
        } else {
            ExitStatus::Ok
        }
    }
}

#[cfg(test)]
mod tests;
