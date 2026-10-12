//! How one project's update ended: `ctxm update` turns it into its exit code, `update --all`
//! into the project's line of the summary.

use ctxm_core::update::UpdatePlan;

use crate::exit::ExitStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// Nothing new: nothing was asked or written.
    UpToDate,
    /// `--dry-run`: reviewed, nothing written.
    Reviewed,
    /// The user did not answer yes: nothing written.
    Declined,
    Written,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub finish: Finish,
    /// Files the project has conflicted after the update, new or not resolved yet (as planned,
    /// for a dry run or a declined update).
    pub conflicts_left: bool,
}

impl Outcome {
    pub fn of(finish: Finish, plan: &UpdatePlan) -> Self {
        Self {
            finish,
            conflicts_left: plan.conflicted_files() > 0,
        }
    }

    /// 3 when declined; 2 while conflicts are left on disk (ADR-014); otherwise 0.
    pub fn exit_status(self) -> ExitStatus {
        match self.finish {
            Finish::Declined => ExitStatus::Aborted,
            Finish::Reviewed => ExitStatus::Ok,
            Finish::UpToDate | Finish::Written if self.conflicts_left => ExitStatus::Conflicts,
            Finish::UpToDate | Finish::Written => ExitStatus::Ok,
        }
    }
}

#[cfg(test)]
mod tests;
