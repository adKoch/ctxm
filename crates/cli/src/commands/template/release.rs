//! `ctxm template release <name> <version>`: a template released at the version the owner names
//! (REQ-010 §2.2, §2.3, §3, A1.1, A1.5; behaviour `release-template`). The core plans the release
//! and refuses what it must (`plan_release`); the CLI prints the review, asks, and gives the plan
//! to the git library, which commits the released `template.toml` and tags that commit, all or
//! nothing (`ReleaseWriter::store_release`). The CLI decides nothing about the release.
//! The page: `wiki/pages/cli/library-commands/template-release/README.md`.

mod question;
mod review;

use ctxm_core::library::{
    escaped, plan_release, Library, ReleaseError, ReleasePlan, ReleaseRequest, ReleaseWriter,
    WriteError,
};
use ctxm_library_git::GitLibrary;

use super::open_library;
use crate::commands::confirmation::{say_aborted, Confirmation, Identified};
use crate::commands::template::arguments::TemplateReleaseArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn run(
    arguments: &TemplateReleaseArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let releasing = Releasing {
        library: &library,
        arguments,
        output,
    };
    releasing.run()
}

/// One release: the library opened once, what the owner asked for, where it prints.
struct Releasing<'a> {
    library: &'a GitLibrary,
    arguments: &'a TemplateReleaseArguments,
    output: &'a Output,
}

impl Releasing<'_> {
    /// The plan and its review, then the dry run, or the question and the store.
    fn run(&self) -> Result<ExitStatus, CliError> {
        let plan = self.plan()?;
        let confirmation = self.confirmation();
        confirmation.check_same_plan(&plan)?;
        review::print(&plan, self.output)?;
        if self.arguments.dry_run {
            review::print_dry_run(&plan, self.output)?;
            return Ok(ExitStatus::Ok);
        }
        let ask = || question::confirmed(&plan, self.output);
        if !confirmation.agreed_when_asked(&plan, || self.plan(), ask)? {
            say_aborted(self.output);
            return Ok(ExitStatus::Aborted);
        }
        self.store(&plan)
    }

    fn confirmation(&self) -> Confirmation<'_> {
        Confirmation {
            command: command_line(self.arguments),
            inputs: "the library",
            changed_while_asked: "the library",
            yes: self.arguments.yes.as_deref(),
        }
    }

    /// The core's plan over the library at the commit it was opened at. Planned again with the
    /// same library, it reads the releases as they are now: a version tagged meanwhile gives
    /// another plan, and a commit meanwhile is refused by the store (`Stale`).
    fn plan(&self) -> Result<ReleasePlan, CliError> {
        let read_at = self.library.commit();
        let request = ReleaseRequest {
            template: &self.arguments.template,
            version: &self.arguments.version,
            read_at: &read_at,
        };
        plan_release(Library::of(self.library), &request).map_err(refused)
    }

    /// Commits and tags the release, then says which commit the tag marks.
    fn store(&self, plan: &ReleasePlan) -> Result<ExitStatus, CliError> {
        let stored = self
            .library
            .store_release(plan.release())
            .map_err(|error| self.store_refused(error))?;
        review::print_released(plan.release(), &stored, self.output)?;
        Ok(ExitStatus::Ok)
    }

    /// The store's refusal. A write that failed leaves no new commit and no tag (3G), but its
    /// reason is git's, so the line adds that and what to do.
    fn store_refused(&self, error: ReleaseError) -> CliError {
        match error {
            ReleaseError::Write(WriteError::Failed(_)) => CliError::Failed(format!(
                "{error}; nothing was released. Fix what stopped the write, then run `{}` again",
                command_line(self.arguments)
            )),
            other => refused(other),
        }
    }
}

/// `ctxm template release <name> <version>`, escaped: the command the refusals say to run again.
fn command_line(arguments: &TemplateReleaseArguments) -> String {
    format!(
        "ctxm template release {} {}",
        escaped(&arguments.template),
        escaped(&arguments.version)
    )
}

/// The core's refusal, or the store's, as one line, its names already escaped. Each says what
/// was written: nothing, or for `ReleaseError::Unfinished` what is left and how to remove it.
fn refused(error: impl std::error::Error) -> CliError {
    CliError::Failed(error.to_string())
}

impl Identified for ReleasePlan {
    fn id(&self) -> &str {
        ReleasePlan::id(self)
    }
}
