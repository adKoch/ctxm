//! `ctxm apply [<template>] [--var name=value]`: plans the apply in the core, shows the review,
//! asks, and writes the files and the history all or nothing (ADR-008, ADR-014 §3). The CLI
//! decides nothing about content: the plan, its identifier and its code-running marks come from
//! `plan_applying`, the write goes through the project adapter. A template added to a project's
//! templates is planned as an update of the whole (ADR-022 §2), so it can leave conflicts (exit
//! code 2, as an update); so is the project's draft, applied when no template is named
//! (`drafted`, REQ-009 §2.6). A written apply registers the project for `ctxm update --all`
//! (ADR-004 decision 7).
// Over 200 lines: the session and the planner it asks; apart, neither reads without the other.

mod added;
mod applied;
mod drafted;
pub(super) mod question;
pub(super) mod review;
pub(super) mod reviewed;
pub(super) mod session;

use std::collections::BTreeMap;

use ctxm_core::apply::{plan_applying, ApplyPlan, ApplyRequest, Applying};
use ctxm_core::history::{AppliedTemplate, TemplatePin};
use ctxm_core::library::Library;
use ctxm_core::rendering::ProjectBuiltins;
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::GitLibrary;

use applied::AppliedPlan;

use super::open_library;
use super::status::project;
use crate::cli::ApplyArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use crate::registry::Registration;
use session::{print_dry_run, Confirmation};

/// Where the template comes from: the `local/` section of the library (ADR-005). The one name
/// `apply` and `draft` use.
pub(super) const SOURCE: &str = "local";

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
    let library = open_library(environment, output)?;
    let planner = Planner::new(&library, template, arguments);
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
        self.print(&plan.review(&self.planner.applied, self.output))?;
        if arguments.dry_run {
            return print_dry_run(plan, self.output);
        }
        let registration = Registration::prepare(&self.planner.applied.name, self.environment)?;
        if !confirmation.agreed(plan, plan_again, self.output)? {
            question::say_aborted();
            return Ok(ExitStatus::Aborted);
        }
        self.write(plan, registration)
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: "apply",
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
        let registered = registration.record();
        self.print_written(plan)?;
        registered?;
        Ok(plan.written_status())
    }

    fn print_written(&self, plan: &impl AppliedPlan) -> Result<(), CliError> {
        let applied = &self.planner.applied;
        if self.output.is_porcelain() {
            return self.output.line(&porcelain::applied(applied));
        }
        self.print(&plan.written(applied))
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// Plans the requested apply against the library at its pinned commit.
struct Planner<'a> {
    library: &'a GitLibrary,
    arguments: &'a ApplyArguments,
    /// The template with the pin the library was opened at: what the history will record.
    applied: AppliedTemplate,
}

impl<'a> Planner<'a> {
    fn new(library: &'a GitLibrary, template: &str, arguments: &'a ApplyArguments) -> Self {
        let applied = AppliedTemplate {
            name: template.to_string(),
            source: SOURCE.to_string(),
            pin: TemplatePin::Commit(library.commit()),
        };
        Self {
            library,
            arguments,
            applied,
        }
    }

    /// The project's first template, or one added to its templates.
    fn plan(&self) -> Result<Applying, CliError> {
        let values: BTreeMap<String, String> = self.arguments.values.iter().cloned().collect();
        let builtins = project_builtins()?;
        let request = ApplyRequest {
            template: &self.applied.name,
            source: &self.applied.source,
            commit: self.applied.pin.commit(),
            values: &values,
            project: &builtins,
        };
        plan_applying(Library::of(self.library), &project(), &request)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    /// The plan again after a `y`, when the first one was the project's first template.
    fn first(&self) -> Result<ApplyPlan, CliError> {
        match self.plan()? {
            Applying::First(plan) => Ok(plan),
            Applying::Added(_) => Err(changed_while_asked()),
        }
    }

    /// The plan again after a `y`, when the first one added a template.
    fn added(&self) -> Result<UpdatePlan, CliError> {
        match self.plan()? {
            Applying::Added(plan) => Ok(plan),
            Applying::First(_) => Err(changed_while_asked()),
        }
    }
}

/// The project's templates changed while the question waited: the plan is another kind.
fn changed_while_asked() -> CliError {
    CliError::Failed(
        "the project changed while the question was asked; nothing was written. Run `ctxm apply` \
         again to review the new plan"
            .to_string(),
    )
}

/// `project.name` and `project.path`: the project folder (after `-C`) and its name.
pub(super) fn project_builtins() -> Result<ProjectBuiltins, CliError> {
    let folder = std::env::current_dir()
        .map_err(|error| CliError::Failed(format!("cannot find the project folder: {error}")))?;
    Ok(ProjectBuiltins::of_folder(&folder))
}
