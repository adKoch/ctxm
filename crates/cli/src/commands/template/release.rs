//! `ctxm template release <name> <version>`: a template released at the version the owner names
//! (REQ-010 §2.2, §2.3, §3, A1.1, A1.5; behaviour `release-template`). The core plans the release
//! and refuses what it must (`plan_release`); the CLI prints the review, asks, and gives the plan
//! to the git library, which commits the released `template.toml` and tags that commit, all or
//! nothing (`ReleaseWriter::store_release`). The CLI decides nothing about the release.
//! The page: `wiki/pages/cli/library-commands/template-release.md`.

mod confirmation;
mod question;
mod review;

use ctxm_core::library::{plan_release, Library, ReleasePlan, ReleaseRequest, ReleaseWriter};
use ctxm_library_git::GitLibrary;

use super::open_library;
use crate::cli::TemplateReleaseArguments;
use crate::commands::apply::question::say_aborted;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use confirmation::Confirmation;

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
        let confirmation = Confirmation::of(self.arguments);
        confirmation.check_same_plan(&plan)?;
        review::print(&plan, self.output)?;
        if self.arguments.dry_run {
            return review::print_dry_run(&plan, self.output);
        }
        if !confirmation.agreed(&plan, || self.plan(), self.output)? {
            say_aborted();
            return Ok(ExitStatus::Aborted);
        }
        self.store(&plan)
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
            .map_err(refused)?;
        review::print_released(plan.release(), &stored, self.output)?;
        Ok(ExitStatus::Ok)
    }
}

/// The core's refusal, or the store's, as one line: each says itself whether anything was
/// written (`ReleaseError::Unfinished` names what is left), its names already escaped.
fn refused(error: impl std::error::Error) -> CliError {
    CliError::Failed(error.to_string())
}
