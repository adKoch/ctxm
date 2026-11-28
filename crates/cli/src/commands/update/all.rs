//! `ctxm update --all <template> [--var name=value] [--dry-run]`: `ctxm update` for every project
//! the registry lists under the template, in path order, each reviewed and asked on its own
//! (ADR-004 decisions 7-8). Missing projects and ones no longer managed are flagged and skipped;
//! a project in a git working tree with uncommitted changes is warned about before its question.
//! The first project left with conflicts, or failing, stops the run: the rest are not done.

mod summary;
mod visit;

use ctxm_core::library::{escaped, LibraryStore};
use ctxm_library_git::GitLibrary;

use super::{Moves, Run};
use crate::commands::open_library;
use crate::commands::UpdateArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::registry::RegistryFile;
use summary::{Ending, Summary};

pub fn run(
    template: &str,
    arguments: &UpdateArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    refuse_yes(arguments)?;
    let library = open_library(environment, output)?;
    check_in_library(&library, template)?;
    let registry = RegistryFile::locate(environment)?.load()?;
    let run = Run {
        library: &library,
        arguments,
        moves: Moves::Every,
        output,
    };
    let summary = update_each(&run, template, &registry.projects(template));
    summary.print(output)?;
    Ok(summary.exit_status())
}

/// A plan identifier names one project's plan, so `--yes` cannot answer for several.
fn refuse_yes(arguments: &UpdateArguments) -> Result<(), CliError> {
    if arguments.yes.is_none() {
        return Ok(());
    }
    Err(CliError::Failed(
        "`--all` cannot be used with `--yes`: a plan identifier names one project's plan; nothing \
         was written. Run `ctxm update --all <template>` to be asked per project, or `ctxm -C \
         <project> update --yes <identifier>` for one"
            .to_string(),
    ))
}

fn check_in_library(library: &GitLibrary, template: &str) -> Result<(), CliError> {
    let names = library.list_templates()?;
    if names.iter().any(|name| name == template) {
        return Ok(());
    }
    Err(CliError::Failed(format!(
        "the library has no template {}; nothing was written. `ctxm templates` lists them",
        escaped(template)
    )))
}

/// Each project in turn, until one stops the run; the rest are listed as not done.
fn update_each(run: &Run, template: &str, projects: &[&str]) -> Summary {
    let mut summary = Summary::new(template, run.arguments.dry_run);
    let mut waiting = projects.iter();
    for path in waiting.by_ref() {
        let ending = visit::visit(run, template, path);
        summary.add(path, ending);
        if ending.stops() {
            break;
        }
    }
    waiting.for_each(|path| summary.add(path, Ending::NotDone));
    summary
}
