//! `ctxm apply` with no template: the project's draft (`ctxm draft`) becomes its setup (REQ-009
//! §2.6, §2a.2). The core plans it with `plan_draft`, the one planning path `ctxm draft show`
//! previews, so without `--var` the files written are byte for byte the ones shown. `--var`
//! values join the draft's for this plan (`Draft::with_given_values`, REQ-011 §2): the plan, its
//! identifier and the lock then differ from the preview's, and `draft.toml` is only read. The
//! review, `--dry-run`, `--yes` and the question are every apply's; a `--yes` identifier the plan
//! no longer has says whether the library moved since the draft was made, and which `--var`
//! values it was planned with.

mod refusals;
mod registered;
mod review;
mod reviewed;

use ctxm_core::draft::{plan_draft, read_draft, Draft, DraftPlan, PreviewRequest};
use ctxm_core::history::WritePlan;
use ctxm_core::library::Library;
use ctxm_core::update::{UpdatePlan, UpdatedFile};
use ctxm_library_git::GitLibrary;

use super::applied::AppliedPlan;
use super::session::{self, print_dry_run, ReviewedPlan};
use super::{project_builtins, COMMAND, LIBRARY_INPUTS, SOURCE};
use crate::commands::clashes;
use crate::commands::confirmation::{say_aborted, Confirmation, Identified, THE_PROJECT};
use crate::commands::open_library;
use crate::commands::status::project;
use crate::commands::ApplyArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use refusals::{failed, given_value_refused, no_draft, AnotherPlan};
use registered::Registered;

pub fn run(
    arguments: &ApplyArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let stored = read_draft(&project()).map_err(failed)?;
    let stored = stored.ok_or_else(no_draft)?;
    let draft = stored.with_given_values(&arguments.values);
    let draft = draft.map_err(given_value_refused)?;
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
        self.check_named_plan(plan, draft)?;
        self.print(&review::lines(plan, draft, self.output))?;
        clashes::note_unread(plan.plan().clashes(), self.output);
        if self.arguments.dry_run {
            return print_dry_run(plan, self.output);
        }
        let registered = Registered::prepare(plan, self.environment)?;
        if !confirmation.agreed(plan, plan_again, self.output)? {
            say_aborted(self.output);
            return Ok(ExitStatus::Aborted);
        }
        self.write(plan, registered)
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: COMMAND.to_string(),
            changed_while_asked: THE_PROJECT,
            inputs: LIBRARY_INPUTS,
            yes: self.arguments.yes.as_deref(),
        }
    }

    /// `--yes` names this plan, or was not given. Checked before the review is printed.
    fn check_named_plan(&self, plan: &DraftPlan, draft: &Draft) -> Result<(), CliError> {
        match self.arguments.yes.as_deref() {
            Some(identifier) if identifier != plan.id() => Err(AnotherPlan {
                identifier,
                plan,
                draft,
                given: &self.arguments.values,
            }
            .refusal()),
            _ => Ok(()),
        }
    }

    /// Writes the plan, registers the project under its templates and says what was written.
    fn write(&self, plan: &DraftPlan, registered: Registered) -> Result<ExitStatus, CliError> {
        session::write(plan)?;
        // The files are written: that is reported even when the registry cannot be saved.
        let recorded = registered.record(self.environment, self.output);
        self.print(&review::written(plan, self.output))?;
        recorded?;
        Ok(plan.plan().written_status())
    }

    fn print(&self, lines: &[String]) -> Result<(), CliError> {
        lines.iter().try_for_each(|line| self.output.line(line))
    }
}

/// Plans the draft as `ctxm draft show` does: each template at its pin, one without a pin at the
/// library's current commit.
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
        plan_draft(Library::of(self.library), &project(), &request).map_err(failed)
    }
}

impl Identified for DraftPlan {
    fn id(&self) -> &str {
        UpdatePlan::id(self.plan())
    }
}

impl ReviewedPlan for DraftPlan {
    type File = UpdatedFile;

    fn files(&self) -> &[Self::File] {
        UpdatePlan::files(self.plan())
    }

    fn write_plan(&self) -> &WritePlan {
        UpdatePlan::write_plan(self.plan())
    }
}
