//! `ctxm unapply --template <name>` while other templates stay (REQ-009 §2.2, ADR-022 §2): the
//! core plans the templates left as one whole at their pin (`plan_unapplying`), so the library
//! is opened at that pin, never at its current commit. Files only the template wrote get their
//! originals back; shared files keep the others' parts and the owner's edits, or are left
//! conflicted as an update leaves them (exit 2). The steps are every unapply's (`session.rs`).

mod review;

use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::{CommitPin, CommitProblem, Library, LibraryError, PinOrigin};
use ctxm_core::unapply::{self, pin_after_instance, plan_unapplying, TakeOut};
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::{GitLibrary, OpenError};

use super::session::{self, Unapplying};
use super::Asked;
use crate::commands::apply::project_builtins;
use crate::commands::clashes;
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
    let left = pin_after_instance(&before, &template.instance()).expect("another template is left");
    let library = open_library_at(asked, left)?;
    let taking_out = TakingOut {
        library: &library,
        template,
        before,
        asked,
    };
    session::run(&taking_out)
}

/// Finds the library, says which one, and opens it at the commit the templates left are
/// pinned to, the pin of `left`, the first of them.
fn open_library_at(asked: &Asked, left: &AppliedTemplate) -> Result<GitLibrary, CliError> {
    let location = location::resolve(asked.environment)?;
    asked.output.announce_library(&location)?;
    ensure_exists(&location)?;
    GitLibrary::open_at(&location.path, left.pin.commit())
        .map_err(|error| pin_refused(&left.name, error))
}

/// A pin the library cannot be opened at is refused naming the template that holds it, in the
/// core's words for a recorded commit pin; the library's path was announced already.
fn pin_refused(template: &str, error: OpenError) -> CliError {
    let (commit, problem) = match &error {
        OpenError::NotARepository { .. } => return error.into(),
        OpenError::UnknownCommit { commit, .. } => (commit, CommitProblem::NotHeld),
        OpenError::AmbiguousCommit { commit, .. } => (commit, CommitProblem::Ambiguous),
        OpenError::NotACommitId { commit, .. } => (commit, CommitProblem::NotACommitId),
    };
    let pin = CommitPin {
        template,
        commit,
        origin: PinOrigin::Recorded,
    };
    CliError::Failed(LibraryError::CommitPin(pin.refused(problem)).to_string())
}

/// One template taken out: the library at the others' pin, the template with its pin, the
/// history before, the user.
struct TakingOut<'a> {
    library: &'a GitLibrary,
    template: AppliedTemplate,
    before: History,
    asked: &'a Asked<'a>,
}

impl Unapplying for TakingOut<'_> {
    type Plan = UpdatePlan;

    fn asked(&self) -> &Asked<'_> {
        self.asked
    }

    fn before(&self) -> &History {
        &self.before
    }

    fn plan(&self) -> Result<UpdatePlan, CliError> {
        let builtins = project_builtins()?;
        let request = TakeOut {
            template: &self.template.name,
            presets: &self.template.presets,
            project: &builtins,
        };
        match plan_unapplying(Library::of(self.library), &project(), &request) {
            Ok(unapply::Unapplying::Others(plan)) => Ok(plan),
            Ok(unapply::Unapplying::Last(_)) => Err(templates_changed()),
            Err(error) => Err(CliError::Failed(error.to_string())),
        }
    }

    fn print_review(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        clashes::note_unread(plan.clashes(), self.asked.output);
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

    fn history_after(plan: &UpdatePlan) -> Option<&History> {
        Some(plan.history())
    }

    fn print_written(&self, plan: &UpdatePlan) -> Result<(), CliError> {
        if self.asked.output.is_porcelain() {
            let left = template_left(plan, &self.template);
            let record = porcelain::unapplied(&self.template, &left);
            return self.asked.output.line(&record);
        }
        self.asked.print(&review::written(plan, &self.template))
    }

    /// ADR-014: 2 while the write leaves conflicts to resolve.
    fn written_status(plan: &UpdatePlan) -> ExitStatus {
        if plan.conflicted_files() > 0 {
            ExitStatus::Conflicts
        } else {
            ExitStatus::Ok
        }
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
    let label = template.label();
    let of_template = history.files.iter().filter(|file| file.belongs_to(&label));
    let target = template.instance();
    TemplateLeft {
        files: of_template.count(),
        applied: history
            .templates
            .iter()
            .any(|t| t.matches_instance(&target)),
    }
}
