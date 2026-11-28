//! The version facts `ctxm status` adds to the project's templates and files: what a template
//! never released, a newer version, a link to an older one and two pins writing one entry say
//! (REQ-010 f, g). They are read against the library, when there is one.

use std::io::Write;

use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::{escaped, Library};
use ctxm_core::status::{project_versions, ClashGroup, ProjectVersions, ProjectVersionsError};
use ctxm_library_git::GitLibrary;

use crate::environment::Environment;
use crate::error::CliError;
use crate::location;
use crate::output::Output;
use crate::porcelain;

/// The facts of `templates` read at their pins. `None` where there are none to give: no library
/// at its location, or one that cannot be opened or cannot read the pins (`left_out`), so a project is still listed
/// where its library is gone. A pin whose release moved is refused. The library is announced as
/// every command that opens it does.
pub(super) fn read(
    templates: &[AppliedTemplate],
    environment: &Environment,
    output: &Output,
) -> Result<Option<ProjectVersions>, CliError> {
    let location = location::resolve(environment)?;
    if !location.path.exists() {
        return Ok(None);
    }
    output.announce_library(&location)?;
    let library = match GitLibrary::open(&location.path) {
        Ok(library) => library,
        Err(error) => return Ok(left_out(&error.to_string())),
    };
    match project_versions(Library::of(&library), templates) {
        Ok(versions) => Ok(Some(versions)),
        Err(ProjectVersionsError::Library(error)) => Ok(left_out(&error.to_string())),
        Err(refused) => Err(CliError::Failed(refused.to_string())),
    }
}

/// A library that cannot be opened or say what the pins read (a commit it no longer holds) leaves the facts
/// out, so the project's conflicts still exit 2; the reason is a note.
fn left_out(reason: &str) -> Option<ProjectVersions> {
    let _ = writeln!(std::io::stderr(), "note: version facts left out: {reason}");
    None
}

pub(super) fn print_records(versions: &ProjectVersions, output: &Output) -> Result<(), CliError> {
    for warning in &versions.warnings {
        output.line(&porcelain::version_warning(warning))?;
    }
    for group in &versions.clashes {
        output.line(&porcelain::clash(group))?;
    }
    Ok(())
}

pub(super) fn print_summary(versions: &ProjectVersions, output: &Output) -> Result<(), CliError> {
    for warning in &versions.warnings {
        output.line(&format!("warning: {warning}"))?;
    }
    for group in &versions.clashes {
        print_clash(group, output)?;
    }
    Ok(())
}

/// The group's headline, then each entry the two pins share, indented.
fn print_clash(group: &ClashGroup, output: &Output) -> Result<(), CliError> {
    output.line(&format!("warning: {}", group.headline()))?;
    for entry in &group.entries {
        let (fragment, target) = (escaped(&entry.fragment), escaped(&entry.target));
        output.line(&format!("    `{fragment}` to `{target}`"))?;
    }
    Ok(())
}
