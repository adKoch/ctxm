//! `ctxm template add <name> <file> --target … --merge-type … [--render] [--as <path>]` and
//! `ctxm template add <name> <folder> [--merge-type …] [--render]`: the template as stored, its
//! entries kept as they are, plus one entry per file read, written at
//! `local/fragments/<name>/<path>` (ADR-019 §1; a folder: REQ-005 §2.3). Every file goes into the
//! one plan, so the core's rules hold for each and the library gets one commit or none.

mod addition;
mod changed;
mod file;
mod folder;
mod stored_request;

use ctxm_core::library::{plan_template_edit, AuthorPlan, Library};
use ctxm_library_git::GitLibrary;

use super::stored::{self, Added};
use super::{refused, store};
use crate::commands::open_library;
use crate::commands::template::arguments::TemplateAddArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
use addition::Addition;

pub fn run(
    arguments: &TemplateAddArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let addition = Addition::read(arguments)?;
    let plan = plan_addition(&library, &arguments.template, &addition)?;
    let commit = store(&library, &plan)?;
    let added = Added::appended(&plan, &addition.executables());
    stored::print_added(&added, &commit, output)?;
    Ok(ExitStatus::Ok)
}

/// The stored template with the added entries appended, refused by the core's rules or when it
/// would change an entry the template has.
fn plan_addition(
    library: &GitLibrary,
    template: &str,
    addition: &Addition,
) -> Result<AuthorPlan, CliError> {
    let mut request = stored_request::of(library, template);
    let kept = stored_request::kept_fragments(&request);
    request.entries.extend(addition.entries());
    let plan = plan_template_edit(Library::of(library), &request).map_err(refused)?;
    changed::refuse_changed_entries(library, &addition.fragments_of(template), &kept)?;
    Ok(plan)
}
