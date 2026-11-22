//! `ctxm apply` with no template: the project's draft (`ctxm draft`) becomes its setup (REQ-009
//! §2.6, §2a.2). The core plans it with `plan_draft`, the one planning path `ctxm draft show`
//! previews, so the files written are byte for byte the ones shown. The review, `--dry-run`,
//! `--yes` and the question are every apply's; a `--yes` identifier the plan no longer has says
//! whether the library moved since the draft was made.

mod registered;
mod review;
mod reviewed;

use ctxm_core::draft::{plan_draft, read_draft, Draft, DraftPlan, PreviewRequest};
use ctxm_core::history::WritePlan;
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdatePlan, UpdatedFile};
use ctxm_library_git::GitLibrary;

use super::applied::AppliedPlan;
use super::session::{self, print_dry_run, Confirmation, ReviewedPlan};
use super::{project_builtins, question, LIBRARY_INPUTS, SOURCE};
use crate::cli::ApplyArguments;
use crate::commands::open_library;
use crate::commands::status::project;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use registered::Registered;

pub fn run(
    arguments: &ApplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let stored = read_draft(&project()).map_err(failed)?;
    let stored = stored.ok_or_else(no_draft)?;
    let draft = with_values(stored, &arguments.values);
    let library = open_library(environment, output)?;
    let planner = Planner {
        library: &library,
        draft: &draft,
    };
    let session = Session {
        arguments,
        environment,
        output,
    };
    session.run(&planner.plan()?, &draft, || planner.plan())
}

/// One apply of the draft: what was asked, where it registers the project, where it prints.
struct Session<'a> {
    arguments: &'a ApplyArguments,
    environment: &'a Environment,
    output: &'a Output,
}

impl Session<'_> {
    /// The review, then the dry run or the question, the write and the summary; `plan_again`
    /// makes the plan again after a `y`.
    fn run(
        &self,
        plan: &DraftPlan,
        draft: &Draft,
        plan_again: impl Fn() -> Result<DraftPlan, CliError>,
    ) -> Result<ExitStatus, CliError> {
        let confirmation = self.confirmation();
        check_named_plan(confirmation.yes, plan)?;
        self.print(&review::lines(plan, draft, self.output))?;
        if self.arguments.dry_run {
            return print_dry_run(plan, self.output);
        }
        let registered = Registered::prepare(plan, self.environment)?;
        if !confirmation.agreed(plan, plan_again, self.output)? {
            question::say_aborted();
            return Ok(ExitStatus::Aborted);
        }
        self.write(plan, registered)
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: "apply",
            inputs: LIBRARY_INPUTS,
            yes: self.arguments.yes.as_deref(),
        }
    }

    /// Writes the plan, registers the project under its templates and says what was written.
    fn write(&self, plan: &DraftPlan, registered: Registered) -> Result<ExitStatus, CliError> {
        session::write(plan)?;
        // The files are written: that is reported even when the registry cannot be saved.
        let recorded = registered.record(self.environment);
        self.print(&review::written(plan, self.output))?;
        recorded?;
        Ok(plan.plan().written_status())
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// The draft as this apply plans it: `--var` values join its own, a later one winning. Nothing is
/// stored, so a No or a dry run leaves `draft.toml` as it was.
fn with_values(mut draft: Draft, values: &[(String, String)]) -> Draft {
    draft.values.extend(values.iter().cloned());
    draft
}

/// Plans the draft at the library's current commit, as `ctxm draft show` does.
struct Planner<'a> {
    library: &'a GitLibrary,
    draft: &'a Draft,
}

impl Planner<'_> {
    fn plan(&self) -> Result<DraftPlan, CliError> {
        let builtins = project_builtins()?;
        let request = PreviewRequest {
            draft: self.draft,
            source: SOURCE,
            commit: &self.library.commit(),
            project: &builtins,
        };
        plan_draft(self.library, &project(), &request).map_err(failed)
    }
}

impl ReviewedPlan for DraftPlan {
    type File = UpdatedFile;

    fn id(&self) -> &str {
        UpdatePlan::id(self.plan())
    }

    fn files(&self) -> &[Self::File] {
        UpdatePlan::files(self.plan())
    }

    fn write_plan(&self) -> &WritePlan {
        UpdatePlan::write_plan(self.plan())
    }
}

/// `--yes` names this plan, or was not given. Checked before the review is printed.
fn check_named_plan(yes: Option<&str>, plan: &DraftPlan) -> Result<(), CliError> {
    match yes {
        Some(identifier) if identifier != plan.id() => Err(another_plan(identifier, plan)),
        _ => Ok(()),
    }
}

/// REQ-009 §2a.2: the plan changed since it was shown, and the library moved when it did.
fn another_plan(identifier: &str, plan: &DraftPlan) -> CliError {
    let moved = match plan.library_changed() {
        true => format!(
            " (the library moved since the draft was made: it is planned at commit {} now)",
            escaped(&plan.commit)
        ),
        false => String::new(),
    };
    CliError::Failed(format!(
        "the plan changed since `--yes {}` was shown{moved}; nothing was written. Run `ctxm \
         apply --dry-run` again to review the new plan",
        escaped(identifier)
    ))
}

/// Neither a template named nor a draft to apply.
fn no_draft() -> CliError {
    CliError::Failed(
        "there is no draft in this project to apply; name a template (`ctxm apply <template>`) or \
         make a draft (`ctxm draft add <template>`)"
            .to_string(),
    )
}

/// A core error, already escaped where it names a part.
fn failed(error: impl std::fmt::Display) -> CliError {
    CliError::Failed(error.to_string())
}
