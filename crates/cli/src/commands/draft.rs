//! `ctxm draft`: the project's setup made and read before anything is written (REQ-009 §2.3–2.5,
//! §2a.1–2a.3, §2a.7; ADR-022 §4). The core starts, checks, stores and previews the draft
//! (`ctxm_core::draft`); the CLI picks the step, reads the one file `add-file` names and prints.
//! Every edit writes only `.ctxm/draft/`; `show --out` writes only its folder, never the project.

mod arguments;
mod edit;
mod lines;
mod out;
mod pinned;
mod printed;
mod show;
mod value;

#[cfg(test)]
mod tests;

use ctxm_core::draft::compose_draft_removal;
use ctxm_core::history::{ProjectFiles, DRAFT_PATH};

use super::status::project;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub use arguments::DraftCommand;
// The one text of the values: `draft`'s printout and the review of applying it.
pub(super) use printed::values_shown;

pub fn run(
    command: &DraftCommand,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    match command {
        DraftCommand::Add(arguments) => edit::add(arguments, environment, output),
        DraftCommand::Remove { template } => edit::remove(template, environment, output),
        DraftCommand::AddFile(arguments) => edit::add_file(arguments, environment, output),
        DraftCommand::RemoveFile { target } => edit::remove_file(target, environment, output),
        DraftCommand::SetVar { assignment } => value::set(assignment, environment, output),
        DraftCommand::RemoveVar { name } => value::remove(name, environment, output),
        DraftCommand::Show(arguments) => show::run(arguments, environment, output),
        DraftCommand::Drop => drop_draft(output),
    }
}

/// Removes `.ctxm/draft/`; the lock, the stored copies and the files stay. A draft that no longer
/// reads can still be dropped, so only its file is looked for.
fn drop_draft(output: &Output) -> Result<ExitStatus, CliError> {
    let mut project = project();
    if project.read(DRAFT_PATH).map_err(failed)?.is_none() {
        return Err(no_draft());
    }
    let plan = compose_draft_removal(&project).map_err(failed)?;
    project.write_all(&plan).map_err(failed)?;
    printed::dropped(output)?;
    Ok(ExitStatus::Ok)
}

/// The project has no `.ctxm/draft/draft.toml`.
fn no_draft() -> CliError {
    CliError::Failed(
        "there is no draft in this project; start one with `ctxm draft add <template>`".to_string(),
    )
}

/// A core error, already escaped where it names a part.
fn failed(error: impl std::fmt::Display) -> CliError {
    CliError::Failed(error.to_string())
}

/// A refused step: the reason, and that the draft was left as it was.
fn refused(reason: impl std::fmt::Display) -> CliError {
    CliError::Failed(format!("{reason}; nothing was written"))
}
