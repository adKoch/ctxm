//! `ctxm template new <name>` and `ctxm template add <name> <file>`: a template written in ctxm
//! (REQ-004 §3.1, ADR-019). The core plans each step (`plan_new_template`, `plan_template_edit`),
//! refuses what it must and marks what can run code; the git library stores the plan as one
//! commit. The CLI decides nothing about the template and reads only the file it is given
//! (ADR-019 §5).

mod add;
mod stored;

use std::collections::BTreeMap;

use ctxm_core::library::{
    plan_new_template, AuthorError, AuthorPlan, AuthorRequest, LibraryWriter,
};
use ctxm_library_git::GitLibrary;

use super::open_library;
use crate::cli::{TemplateCommand, TemplateNewArguments};
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn run(
    command: &TemplateCommand,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    match command {
        TemplateCommand::New(arguments) => new(arguments, environment, output),
        TemplateCommand::Add(arguments) => add::run(arguments, environment, output),
    }
}

/// Creates the template with its description and no entries.
fn new(
    arguments: &TemplateNewArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let request = AuthorRequest {
        name: arguments.name.clone(),
        description: arguments.description.clone(),
        variables: BTreeMap::new(),
        entries: Vec::new(),
    };
    let plan = plan_new_template(&library, &request).map_err(refused)?;
    refuse_unstored(&plan)?;
    let commit = store(&library, &plan)?;
    stored::print_created(&plan, &commit, output)?;
    Ok(ExitStatus::Ok)
}

/// A new template with nothing in it plans an empty `template.toml`, which the core counts as
/// no change, so the library would store nothing; refused rather than reported as created.
fn refuse_unstored(plan: &AuthorPlan) -> Result<(), CliError> {
    if !plan.changes_nothing() {
        return Ok(());
    }
    Err(CliError::Failed(
        "an empty template cannot be stored yet; give it a --description, nothing was written"
            .to_string(),
    ))
}

/// Stores the plan on the commit the library was opened at: a library that moved since the plan
/// was made is refused (`Stale`), with nothing written.
fn store(library: &GitLibrary, plan: &AuthorPlan) -> Result<String, CliError> {
    library
        .store_template(plan, &library.commit())
        .map_err(|error| CliError::Failed(error.to_string()))
}

/// The core's reason, already escaped; nothing was planned, so nothing was written.
fn refused(error: AuthorError) -> CliError {
    CliError::Failed(format!("{error}; nothing was written"))
}
