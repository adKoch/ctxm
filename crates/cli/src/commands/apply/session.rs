//! The steps after the review that `apply`, `update` and `unapply` share (ADR-008, ADR-014 §3):
//! the shared confirmation (`commands/confirmation.rs`) with the question about the plan's files,
//! then the write, all or nothing, through the project adapter.

use ctxm_core::apply::ApplyPlan;
use ctxm_core::history::{ProjectFiles, WritePlan};

use super::reviewed::ReviewedFile;
use super::{question, review};
use crate::commands::confirmation::{Confirmation, Identified};
use crate::commands::status::project;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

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

impl Confirmation<'_> {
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
