//! The steps that change the draft: each reads the stored draft (or starts one from the project
//! with `start_draft`), changes it, and stores it with `compose_draft`, whose checks refuse what a
//! stored draft must not hold (a target inside `.ctxm/`, an unsafe path), writing nothing then.

use std::fs;
use std::path::Path;

use ctxm_core::draft::{compose_draft, pin_for_draft, read_draft, start_draft, Draft, OwnFragment};
use ctxm_core::history::{ProjectFiles, TemplatePin};
use ctxm_core::library::{escaped, Library};
use ctxm_core::MergeType;
use ctxm_library_git::GitLibrary;

use super::arguments::{DraftAddArguments, DraftAddFileArguments};
use super::{failed, printed, refused};
use crate::commands::named::Named;
use crate::commands::open_library;
use crate::commands::status::project;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

/// Adds a template at the end of the draft's templates, pinned to the version or commit the user
/// named, or to its latest version.
pub fn add(
    arguments: &DraftAddArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let named = Named::read(&arguments.template, arguments.commit.as_deref())?;
    let library = open_library(environment, output)?;
    let pin = chosen_pin(&library, &named)?;
    let mut draft = current(&library)?;
    if draft.templates.contains(&named.name) {
        return Err(refused(format!(
            "template `{}` is already in the draft",
            escaped(&named.name)
        )));
    }
    draft.add_template(named.name, pin);
    store(&draft, output)
}

pub fn remove(
    template: &str,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    if !draft.remove_template(template) {
        return Err(refused(format!(
            "template `{}` is not in the draft",
            escaped(template)
        )));
    }
    store(&draft, output)
}

/// Adds the named file's content as an own fragment, or gives a target the draft has new
/// content and settings in its place.
pub fn add_file(
    arguments: &DraftAddFileArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let fragment = own_fragment(arguments)?;
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    match draft
        .own
        .iter_mut()
        .find(|own| own.target == fragment.target)
    {
        Some(stored) => *stored = fragment,
        None => draft.own.push(fragment),
    }
    store(&draft, output)
}

pub fn remove_file(
    target: &str,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let library = open_library(environment, output)?;
    let mut draft = current(&library)?;
    let Some(index) = draft.own.iter().position(|own| own.target == target) else {
        return Err(refused(format!(
            "`{}` is not one of the draft's own files",
            escaped(target)
        )));
    };
    draft.own.remove(index);
    store(&draft, output)
}

/// The stored draft, or one started from the project at the library's commit (REQ-009 §2a.1).
pub(super) fn current(library: &GitLibrary) -> Result<Draft, CliError> {
    let project = project();
    match read_draft(&project).map_err(failed)? {
        Some(draft) => Ok(draft),
        None => start_draft(&project, &library.commit()).map_err(failed),
    }
}

/// Stores the draft in `.ctxm/draft/`, all or nothing, and prints it.
pub(super) fn store(draft: &Draft, output: &Output) -> Result<ExitStatus, CliError> {
    let mut project = project();
    let plan = compose_draft(&project, draft).map_err(refused)?;
    project.write_all(&plan).map_err(failed)?;
    printed::draft(draft, output)?;
    Ok(ExitStatus::Ok)
}

fn own_fragment(arguments: &DraftAddFileArguments) -> Result<OwnFragment, CliError> {
    let merge_type = arguments
        .merge_type
        .as_deref()
        .map(merge_type)
        .transpose()?;
    Ok(OwnFragment {
        target: arguments.target.clone(),
        merge_type,
        render: arguments.render,
        content: read_content(&arguments.file)?,
    })
}

fn merge_type(name: &str) -> Result<MergeType, CliError> {
    name.parse()
        .map_err(|_| refused(format!("unknown merge type `{}`", escaped(name))))
}

fn read_content(file: &Path) -> Result<Vec<u8>, CliError> {
    fs::read(file).map_err(|error| CliError::io("read", file, &error))
}

/// The pin the core chooses for the named template, which it has read there; a refusal says that
/// nothing was written, as `apply`'s does.
fn chosen_pin(library: &GitLibrary, named: &Named) -> Result<TemplatePin, CliError> {
    pin_for_draft(Library::of(library), &named.name, &named.to)
        .map_err(|error| named.refused(&error))
}
