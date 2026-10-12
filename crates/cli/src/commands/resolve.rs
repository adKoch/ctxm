//! `ctxm resolve <file>`: marks a conflict the user fixed as done (ADR-004, ADR-014). The core
//! decides whether it may be (`ctxm_core::resolve`); this writes its plan, the lock alone,
//! through the adapter. Exits 2 while other conflicts are left.

use ctxm_core::history::ProjectFiles;
use ctxm_core::library::escaped;
use ctxm_core::resolve::{plan_resolve, ResolveError, ResolvePlan};

use super::status::{conflicts_status, not_managed, project};
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

pub fn run(file: &str, output: &Output) -> Result<ExitStatus, CliError> {
    let mut project = project();
    let plan = plan_resolve(&project, file).map_err(refused)?;
    project
        .write_all(plan.write_plan())
        .map_err(|error| CliError::Failed(error.to_string()))?;
    print_resolved(file, &plan, output)?;
    Ok(conflicts_status(plan.conflicts_left()))
}

fn refused(error: ResolveError) -> CliError {
    match error {
        ResolveError::NotManaged => not_managed(),
        other => CliError::Failed(other.to_string()),
    }
}

fn print_resolved(file: &str, plan: &ResolvePlan, output: &Output) -> Result<(), CliError> {
    let left = plan.conflicts_left();
    if output.is_porcelain() {
        return output.line(&porcelain::resolved(file, left));
    }
    output.line(&format!("resolved {}", escaped(file)))?;
    match left {
        0 => Ok(()),
        1 => output.line("1 conflicted file is left; `ctxm status` lists it"),
        _ => output.line(&format!(
            "{left} conflicted files are left; `ctxm status` lists them"
        )),
    }
}
