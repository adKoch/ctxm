//! `ctxm unapply [<file>] [--take-original] [--dry-run | --yes <identifier>]`: takes the project's
//! template out, or one file of it, giving the originals back with the user's edits kept where
//! they merge cleanly; with `--take-original`, one file's original exactly as it was (ADR-004,
//! ADR-014, ADR-016; REQ-001 §6). The plan, its kept files and its identifier come from
//! `plan_unapply`; the review, the question and the write are the apply's (`apply/session.rs`).
//! No library is opened: everything comes from `.ctxm/`. A project whose template leaves its
//! history (whole, or with its last file, whatever the request) leaves the registry too.

mod review;

use ctxm_core::history::AppliedTemplate;
use ctxm_core::unapply::{plan_unapply, UnapplyPlan, UnapplyRequest};

use super::apply::session::{self, Confirmation};
use super::apply::{question, review::dry_run_hint};
use super::status::project;
use super::update::planner::applied_project;
use crate::cli::UnapplyArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
use crate::registry::Registration;
use review::template_left;

pub fn run(
    arguments: &UnapplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let unapply = Unapply {
        request: Request::of(arguments)?,
        template: applied_project("an unapply")?.template,
        arguments,
        output,
    };
    let plan = unapply.plan()?;
    unapply.confirmation().check_same_plan(&plan)?;
    unapply.print_review(&plan)?;
    if arguments.dry_run {
        return unapply.print_dry_run(&plan);
    }
    unapply.ask_and_write(&plan, environment)
}

/// What the user asked to unapply.
enum Request {
    /// The project's template, every file of it.
    Template,
    File(String),
    TakeOriginal(String),
}

impl Request {
    fn of(arguments: &UnapplyArguments) -> Result<Self, CliError> {
        match (&arguments.file, arguments.take_original) {
            (None, false) => Ok(Self::Template),
            (Some(file), false) => Ok(Self::File(file.clone())),
            (Some(file), true) => Ok(Self::TakeOriginal(file.clone())),
            (None, true) => Err(no_file_to_take()),
        }
    }
}

fn no_file_to_take() -> CliError {
    CliError::Failed(
        "`--take-original` takes one file's original back: name the file, as in `ctxm unapply \
         --take-original <file>`; nothing was written"
            .to_string(),
    )
}

/// One unapply: what was asked, of which template, and where it prints.
struct Unapply<'a> {
    request: Request,
    /// The project's template, with the pin its history records.
    template: AppliedTemplate,
    arguments: &'a UnapplyArguments,
    output: &'a Output,
}

impl Unapply<'_> {
    /// The plan of the request against the project's history as it is now.
    fn plan(&self) -> Result<UnapplyPlan, CliError> {
        plan_unapply(&project(), self.core_request())
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    fn core_request(&self) -> UnapplyRequest<'_> {
        match &self.request {
            Request::Template => UnapplyRequest::Template(&self.template.name),
            Request::File(path) => UnapplyRequest::File(path),
            Request::TakeOriginal(path) => UnapplyRequest::TakeOriginal(path),
        }
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: "unapply",
            inputs: "the project's files",
            yes: self.arguments.yes.as_deref(),
        }
    }

    fn print_review(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.output.is_porcelain() {
            return self.print(&porcelain::unapply_plan(plan, &self.template));
        }
        let heading = review::heading(&self.request, &self.template);
        self.print(&review::lines(plan, &heading, self.output.stdout_style()))
    }

    fn print_dry_run(&self, plan: &UnapplyPlan) -> Result<ExitStatus, CliError> {
        if !self.output.is_porcelain() {
            self.output.line(&dry_run_hint(plan.id()))?;
        }
        Ok(ExitStatus::Ok)
    }

    /// The question (unless `--yes` matched), then the write and the registry.
    fn ask_and_write(
        &self,
        plan: &UnapplyPlan,
        environment: &Environment,
    ) -> Result<ExitStatus, CliError> {
        let registration = self.registration(plan, environment)?;
        if !self
            .confirmation()
            .agreed(plan, || self.plan(), self.output)?
        {
            question::say_aborted();
            return Ok(ExitStatus::Aborted);
        }
        self.write(plan, registration)
    }

    /// The registry, read before the question, when the plan takes the template out of the
    /// history: the project then leaves the registry too. An unreadable registry refuses the
    /// unapply with nothing written, as it refuses an apply.
    fn registration(
        &self,
        plan: &UnapplyPlan,
        environment: &Environment,
    ) -> Result<Option<Registration>, CliError> {
        if template_left(plan, &self.template).applied {
            return Ok(None);
        }
        Registration::prepare(&self.template.name, environment).map(Some)
    }

    /// The files are written: that is reported even when the registry cannot be saved, and the
    /// registry's error comes after it.
    fn write(
        &self,
        plan: &UnapplyPlan,
        registration: Option<Registration>,
    ) -> Result<ExitStatus, CliError> {
        session::write(plan)?;
        let unregistered = registration.map_or(Ok(()), Registration::remove);
        self.print_written(plan)?;
        unregistered?;
        Ok(ExitStatus::Ok)
    }

    fn print_written(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.output.is_porcelain() {
            let left = template_left(plan, &self.template);
            return self
                .output
                .line(&porcelain::unapplied(&self.template, &left));
        }
        self.print(&review::written(plan, &self.template))
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}
