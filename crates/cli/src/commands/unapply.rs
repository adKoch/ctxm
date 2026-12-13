//! `ctxm unapply [<file> | --template <name>] [--take-original] [--dry-run | --yes <identifier>]`:
//! takes the project's templates out, or one of them, or one file, giving the originals back with
//! the user's edits kept where they merge cleanly; with `--take-original`, one file's original
//! exactly as it was (ADR-004, ADR-014, ADR-016; REQ-001 §6, REQ-009 §2.2). The plan, its kept
//! files and its identifier come from `plan_unapply`; the steps are `session.rs`'s, the review,
//! the question and the write the apply's (`apply/session.rs`). No library is opened: everything
//! comes from `.ctxm/`, the own parts kept as plain text when no template is left rendered with
//! the template defaults the lock keeps and the project's values (REQ-011 §3). Only one template
//! of several taken out opens it, at their pin, to re-plan the others (`taking_out.rs`). A
//! template that leaves the project's history leaves the registry too (`registered.rs`).

mod arguments;
mod registered;
mod request;
mod review;
mod session;
mod taking_out;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::unapply::{plan_unapply, UnapplyPlan, UnapplyRequest};

use super::apply::project_builtins;
use super::apply::review::dry_run_hint;
use super::confirmation::{Confirmation, THE_PROJECT};
use super::status::project;
use super::update::planner::applied_project;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;
pub use arguments::UnapplyArguments;
use request::Request;
use review::template_left;
use session::Unapplying;

pub fn run(
    arguments: &UnapplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let request = Request::of(arguments)?;
    let before = applied_project()?.history;
    let templates = request.templates_in(&before)?;
    let asked = Asked {
        arguments,
        environment,
        output,
    };
    if let Some(template) = request.leaves_others(&before) {
        return taking_out::run(template, before, &asked);
    }
    let unapply = Unapply {
        request,
        templates,
        before,
        asked,
    };
    session::run(&unapply)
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
            command: "ctxm unapply".to_string(),
            changed_while_asked: THE_PROJECT,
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

/// An unapply from `.ctxm/` alone: what was asked, the templates it names (every one for
/// `Everything`, else one) with the pins the history records, the history before, the user.
struct Unapply<'a> {
    request: Request,
    templates: Vec<AppliedTemplate>,
    before: History,
    asked: Asked<'a>,
}

impl Unapply<'_> {
    /// On one plain template, 0.6's request, so its plan and identifier stay as they were.
    fn core_request(&self) -> UnapplyRequest<'_> {
        match (&self.request, self.templates.as_slice()) {
            (Request::Everything, [_, _, ..]) => UnapplyRequest::Everything,
            (Request::Everything, _) if self.first_template().presets.is_empty() => {
                UnapplyRequest::Template(&self.first_template().name)
            }
            (Request::Everything, _) => UnapplyRequest::Everything,
            (Request::Template(target), _) => UnapplyRequest::Instance(target),
            (Request::File(path), _) => UnapplyRequest::File(path),
            (Request::TakeOriginal(path), _) => UnapplyRequest::TakeOriginal(path),
        }
    }

    /// The template porcelain's `plan` record names: the first, as an update of several does.
    fn first_template(&self) -> &AppliedTemplate {
        self.templates
            .first()
            .expect("an unapply plans a project that holds a template")
    }
}

impl Unapplying for Unapply<'_> {
    type Plan = UnapplyPlan;

    fn asked(&self) -> &Asked<'_> {
        &self.asked
    }

    fn before(&self) -> &History {
        &self.before
    }

    fn plan(&self) -> Result<UnapplyPlan, CliError> {
        plan_unapply(&project(), self.core_request(), &project_builtins()?)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    fn print_review(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            let records = porcelain::unapply_plan(plan, self.first_template());
            return self.asked.print(&records);
        }
        let heading = review::heading(&self.request, &self.templates);
        let style = self.asked.output.stdout_style();
        self.asked.print(&review::lines(plan, &heading, style))
    }

    fn history_after(plan: &UnapplyPlan) -> Option<&History> {
        plan.history()
    }

    /// Porcelain: an `unapplied` record per template the request names.
    fn print_written(&self, plan: &UnapplyPlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            let unapplied =
                |template| porcelain::unapplied(template, &template_left(plan, template));
            let records: Vec<String> = self.templates.iter().map(unapplied).collect();
            return self.asked.print(&records);
        }
        self.asked.print(&review::written(plan, &self.templates))
    }

    /// An unapply plans no conflict markers: a file it cannot give back is left as it is.
    fn written_status(_: &UnapplyPlan) -> ExitStatus {
        ExitStatus::Ok
    }
}
