//! The steps every unapply takes, whatever it plans: the plan, the check of `--yes`, the review,
//! then the dry-run hint or the question, the write and the registry. An unreadable registry
//! refuses the unapply with nothing written, as it refuses an apply.

use ctxm_core::history::History;

use super::registered::Unregistration;
use super::Asked;
use crate::commands::apply::session::{self, ReviewedPlan};
use crate::commands::confirmation::{say_aborted, Identified};
use crate::error::CliError;
use crate::exit::ExitStatus;

/// One kind of unapply: how it plans, reviews and reports.
pub(super) trait Unapplying {
    type Plan: ReviewedPlan;

    fn asked(&self) -> &Asked<'_>;

    /// The project's history before the unapply.
    fn before(&self) -> &History;

    /// The plan against the project as it is now.
    fn plan(&self) -> Result<Self::Plan, CliError>;

    fn print_review(&self, plan: &Self::Plan) -> Result<(), CliError>;

    /// The history the plan leaves; `None` when nothing of it is left.
    fn history_after(plan: &Self::Plan) -> Option<&History>;

    fn print_written(&self, plan: &Self::Plan) -> Result<(), CliError>;

    /// The exit status once the plan is written.
    fn written_status(plan: &Self::Plan) -> ExitStatus;
}

pub(super) fn run(unapplying: &impl Unapplying) -> Result<ExitStatus, CliError> {
    let plan = unapplying.plan()?;
    let asked = unapplying.asked();
    asked.confirmation().check_same_plan(&plan)?;
    unapplying.print_review(&plan)?;
    if asked.arguments.dry_run {
        return asked.print_dry_run(plan.id());
    }
    ask_and_write(unapplying, &plan)
}

/// The question (unless `--yes` matched), then the write and the registry.
fn ask_and_write<U: Unapplying>(unapplying: &U, plan: &U::Plan) -> Result<ExitStatus, CliError> {
    let asked = unapplying.asked();
    let environment = asked.environment;
    let after = U::history_after(plan);
    let unregistration = Unregistration::prepare(unapplying.before(), after, environment)?;
    let plan_again = || unapplying.plan();
    if !asked
        .confirmation()
        .agreed(plan, plan_again, asked.output)?
    {
        say_aborted(asked.output);
        return Ok(ExitStatus::Aborted);
    }
    session::write(plan)?;
    let unregistered = unregistration.remove(environment);
    unapplying.print_written(plan)?;
    unregistered?;
    Ok(U::written_status(plan))
}
