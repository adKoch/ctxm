//! `ctxm unapply --template <name>` while other templates stay (REQ-009 §2.2, ADR-022 §2): the
//! core plans the templates left as one whole at their pin (`plan_unapplying`), so the library
//! is opened at that pin, never at its current commit. Files only the template wrote get their
//! originals back; shared files keep the others' parts and the owner's edits, or are left
//! conflicted as an update leaves them (exit 2). The review, the question and the write are the
//! apply's (`apply/session.rs`).

mod review;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::unapply::{pin_after, plan_unapplying, TakeOut, Unapplying};
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::GitLibrary;

use super::registered::Unregistration;
use super::Asked;
use crate::commands::apply::{project_builtins, question, session};
use crate::commands::ensure_exists;
use crate::commands::status::project;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::location;
use crate::porcelain::{self, TemplateLeft};

/// Takes `template` out of the project whose history is `before`; others are left in it.
pub(super) fn run(
    template: AppliedTemplate,
    before: History,
    asked: &Asked,
) -> Result<ExitStatus, CliError> {
    let pin = pin_after(&before, &template.name).expect("another template is left");
    let library = open_library_at(asked, &pin.commit)?;
    let taking_out = TakingOut {
        library: &library,
        template,
        before,
        asked,
    };
    taking_out.run()
}

/// Finds the library, says which one, and opens it at the commit the templates left are
/// pinned to.
fn open_library_at(asked: &Asked, commit: &str) -> Result<GitLibrary, CliError> {
    let location = location::resolve(asked.environment)?;
    asked.output.announce_library(&location)?;
    ensure_exists(&location)?;
    Ok(GitLibrary::open_at(&location.path, commit)?)
}

/// One template taken out: the library at the others' pin, the template with its pin, the
/// history before, the user.
struct TakingOut<'a> {
    library: &'a GitLibrary,
    template: AppliedTemplate,
    before: History,
    asked: &'a Asked<'a>,
}

impl TakingOut<'_> {
    fn run(&self) -> Result<ExitStatus, CliError> {
        let plan = self.plan()?;
        self.asked.confirmation().check_same_plan(&plan)?;
        self.print_review(&plan)?;
        if self.asked.arguments.dry_run {
            return self.asked.print_dry_run(plan.id());
        }
        self.ask_and_write(&plan)
    }

    fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let request = TakeOut {
            template: &self.template.name,
            project: &builtins,
        };
        match plan_unapplying(self.library, &project(), &request) {
            Ok(Unapplying::Others(plan)) => Ok(plan),
            Ok(Unapplying::Last(_)) => Err(templates_changed()),
            Err(error) => Err(CliError::Failed(error.to_string())),
        }
    }

    fn print_review(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            return self
                .asked
                .print(&porcelain::update_plan(plan, &self.template));
        }
        let taken_out = review::TakenOut {
            template: &self.template,
            before: &self.before,
        };
        let style = self.asked.output.stdout_style();
        self.asked.print(&review::lines(plan, &taken_out, style))
    }

    /// The question (unless `--yes` matched), then the write and the registry.
    fn ask_and_write(&self, plan: &UpdatePlan) -> Result<ExitStatus, CliError> {
        let environment = self.asked.environment;
        let after = Some(plan.history());
        let unregistration = Unregistration::prepare(&self.before, after, environment)?;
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
        Ok(written_status(plan))
    }

    fn print_written(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            let left = template_left(plan, &self.template);
            let record = porcelain::unapplied(&self.template, &left);
            return self.asked.output.line(&record);
        }
        self.asked.print(&review::written(plan, &self.template))
    }
}

/// Another command took the other templates out while this one was planned.
fn templates_changed() -> CliError {
    CliError::Failed(
        "the project's templates changed while the unapply was planned; nothing was written. Run \
         the command again"
            .to_string(),
    )
}

/// What the history still holds of the template taken out: files held with their original
/// keep it listed.
fn template_left(plan: &UpdatePlan, template: &AppliedTemplate) -> TemplateLeft {
    let history = plan.history();
    let of_template = history
        .files
        .iter()
        .filter(|file| file.belongs_to(&template.name));
    TemplateLeft {
        files: of_template.count(),
        applied: history.templates.iter().any(|t| t.name == template.name),
    }
}

/// ADR-014: 2 while the write leaves conflicts to resolve.
fn written_status(plan: &UpdatePlan) -> ExitStatus {
    if plan.conflicted_files() > 0 {
        ExitStatus::Conflicts
    } else {
        ExitStatus::Ok
    }
}
