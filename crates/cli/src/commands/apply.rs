//! `ctxm apply <template> [--var name=value]`: plans the apply in the core, shows the review, asks,
//! and writes the files and the history all or nothing (ADR-008, ADR-014 §3). The CLI decides
//! nothing about content: the plan, its identifier and its code-running marks come from
//! `plan_apply`, the write goes through the project adapter. A written apply registers the
//! project for `ctxm update --all` (ADR-004 decision 7).

pub(super) mod question;
pub(super) mod review;
pub(super) mod reviewed;
pub(super) mod session;

use std::collections::BTreeMap;

use ctxm_core::apply::{plan_apply, ApplyPlan, ApplyRequest};
use ctxm_core::history::AppliedTemplate;
use ctxm_core::rendering::ProjectBuiltins;
use ctxm_library_git::GitLibrary;

use super::open_library;
use super::status::project;
use crate::cli::ApplyArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use crate::registry::Registration;
use session::Confirmation;

/// Where the template comes from: the `local/` section of the library (ADR-005).
const SOURCE: &str = "local";

/// What can change an apply's or an update's plan between a dry run and `--yes`.
pub(super) const LIBRARY_INPUTS: &str = "the library, the project's files or the values";

pub fn run(
    arguments: &ApplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let planner = Planner::new(&library, arguments);
    let confirmation = Confirmation {
        command: "apply",
        inputs: LIBRARY_INPUTS,
        yes: arguments.yes.as_deref(),
    };
    let plan = planner.plan()?;
    confirmation.check_same_plan(&plan)?;
    print_review(&plan, &planner.applied, output)?;
    if arguments.dry_run {
        return print_dry_run(&plan, output);
    }
    let registration = Registration::prepare(&arguments.template, environment)?;
    if !confirmation.agreed(&plan, || planner.plan(), output)? {
        question::say_aborted();
        return Ok(ExitStatus::Aborted);
    }
    session::write(&plan)?;
    // The files are written: that is reported even when the registry cannot be saved.
    let registered = registration.record();
    print_written(&plan, &planner.applied, output)?;
    registered?;
    Ok(ExitStatus::Ok)
}

/// Plans the requested apply against the library at its pinned commit.
struct Planner<'a> {
    library: &'a GitLibrary,
    arguments: &'a ApplyArguments,
    /// The template with the pin the library was opened at: what the history will record.
    applied: AppliedTemplate,
}

impl<'a> Planner<'a> {
    fn new(library: &'a GitLibrary, arguments: &'a ApplyArguments) -> Self {
        let applied = AppliedTemplate {
            name: arguments.template.clone(),
            source: SOURCE.to_string(),
            commit: library.commit(),
        };
        Self {
            library,
            arguments,
            applied,
        }
    }

    fn plan(&self) -> Result<ApplyPlan, CliError> {
        let values: BTreeMap<String, String> = self.arguments.values.iter().cloned().collect();
        let builtins = project_builtins()?;
        let request = ApplyRequest {
            template: &self.applied.name,
            source: &self.applied.source,
            commit: &self.applied.commit,
            values: &values,
            project: &builtins,
        };
        plan_apply(self.library, &project(), &request)
            .map_err(|error| CliError::Failed(error.to_string()))
    }
}

/// `project.name` and `project.path`: the project folder (after `-C`) and its name.
pub(super) fn project_builtins() -> Result<ProjectBuiltins, CliError> {
    let folder = std::env::current_dir()
        .map_err(|error| CliError::Failed(format!("cannot find the project folder: {error}")))?;
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    Ok(ProjectBuiltins {
        name: name.into_owned(),
        path: folder.to_string_lossy().into_owned(),
    })
}

fn print_review(
    plan: &ApplyPlan,
    applied: &AppliedTemplate,
    output: &Output,
) -> Result<(), CliError> {
    let lines = if output.is_porcelain() {
        porcelain::apply_plan(plan, applied)
    } else {
        review::lines(plan, applied, output.stdout_style())
    };
    lines.iter().try_for_each(|line| output.line(line))
}

fn print_dry_run(plan: &ApplyPlan, output: &Output) -> Result<ExitStatus, CliError> {
    if !output.is_porcelain() {
        output.line(&review::dry_run_hint(plan.id()))?;
    }
    Ok(ExitStatus::Ok)
}

fn print_written(
    plan: &ApplyPlan,
    applied: &AppliedTemplate,
    output: &Output,
) -> Result<(), CliError> {
    if output.is_porcelain() {
        return output.line(&porcelain::applied(applied));
    }
    output.line(&review::written(plan, applied))
}
