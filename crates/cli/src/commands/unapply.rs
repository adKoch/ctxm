//! `ctxm unapply [<file> | --template <name>] [--take-original] [--dry-run | --yes <identifier>]`:
//! takes the project's template out, or one file of it, giving the originals back with the
//! user's edits kept where they merge cleanly; with `--take-original`, one file's original
//! exactly as it was (ADR-004, ADR-014, ADR-016; REQ-001 §6). The plan, its kept files and its
//! identifier come from `plan_unapply`; the review, the question and the write are the apply's
//! (`apply/session.rs`). No library is opened: everything comes from `.ctxm/`. Only one template
//! of several taken out opens it, at their pin, to re-plan the others (`taking_out.rs`, REQ-009
//! §2.2). A template that leaves the project's history leaves the registry too (`registered.rs`).

mod registered;
mod request;
mod review;
mod taking_out;

use ctxm_core::history::{AppliedTemplate, History};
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
use registered::Unregistration;
use request::Request;
use review::template_left;

pub fn run(
    arguments: &UnapplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let request = Request::of(arguments)?;
    let before = applied_project()?.history;
    let template = request.template_in(&before)?;
    let asked = Asked {
        arguments,
        environment,
        output,
    };
    if request.leaves_others(&before) {
        return taking_out::run(template, before, &asked);
    }
    let unapply = Unapply {
        request,
        template,
        before,
        asked,
    };
    unapply.run()
}

/// What the user asked for, and where the command prints.
struct Asked<'a> {
    arguments: &'a UnapplyArguments,
    environment: &'a Environment,
    output: &'a Output,
}

impl Asked<'_> {
    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: "unapply",
            inputs: "the project's files",
            yes: self.arguments.yes.as_deref(),
        }
    }

    /// After a dry run: how to write exactly this plan (people only).
    fn print_dry_run(&self, id: &str) -> Result<ExitStatus, CliError> {
        if !self.output.is_porcelain() {
            self.output.line(&dry_run_hint(id))?;
        }
        Ok(ExitStatus::Ok)
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// One unapply of 0.6: what was asked, of which template, the history before, the user.
struct Unapply<'a> {
    request: Request,
    /// The template the request names, with the pin its history records.
    template: AppliedTemplate,
    before: History,
    asked: Asked<'a>,
}

impl Unapply<'_> {
    fn run(&self) -> Result<ExitStatus, CliError> {
        let plan = self.plan()?;
        self.asked.confirmation().check_same_plan(&plan)?;
        self.print_review(&plan)?;
        if self.asked.arguments.dry_run {
            return self.asked.print_dry_run(plan.id());
        }
        self.ask_and_write(&plan)
    }

    /// The plan of the request against the project's history as it is now.
    fn plan(&self) -> Result<UnapplyPlan, CliError> {
        plan_unapply(&project(), self.core_request())
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    fn core_request(&self) -> UnapplyRequest<'_> {
        match &self.request {
            Request::Everything | Request::Template(_) => {
                UnapplyRequest::Template(&self.template.name)
            }
            Request::File(path) => UnapplyRequest::File(path),
            Request::TakeOriginal(path) => UnapplyRequest::TakeOriginal(path),
        }
    }

    fn print_review(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            return self
                .asked
                .print(&porcelain::unapply_plan(plan, &self.template));
        }
        let heading = review::heading(&self.request, &self.template);
        let style = self.asked.output.stdout_style();
        self.asked.print(&review::lines(plan, &heading, style))
    }

    /// The question (unless `--yes` matched), then the write and the registry. An unreadable
    /// registry refuses the unapply with nothing written, as it refuses an apply.
    fn ask_and_write(&self, plan: &UnapplyPlan) -> Result<ExitStatus, CliError> {
        let environment = self.asked.environment;
        let unregistration = Unregistration::prepare(&self.before, plan.history(), environment)?;
        let output = self.asked.output;
        if !self
            .asked
            .confirmation()
            .agreed(plan, || self.plan(), output)?
        {
            question::say_aborted();
            return Ok(ExitStatus::Aborted);
        }
        session::write(plan)?;
        let unregistered = unregistration.remove(environment);
        self.print_written(plan)?;
        unregistered?;
        Ok(ExitStatus::Ok)
    }

    fn print_written(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            let left = template_left(plan, &self.template);
            let record = porcelain::unapplied(&self.template, &left);
            return self.asked.output.line(&record);
        }
        self.asked.print(&review::written(plan, &self.template))
    }
}
