//! The version facts `ctxm status` adds to the project's templates and files: what a template
//! never released, a newer version, a link to an older one and two pins writing one entry say
//! (REQ-010 f, g). They are read against the library, when there is one.

use std::fmt::Display;
use std::io::Write;
use std::path::Path;

use ctxm_core::history::{AppliedTemplate, PinError};
use ctxm_core::library::{escaped, Library};
use ctxm_core::status::{project_versions, ClashGroup, ProjectVersions, ProjectVersionsError};
use ctxm_library_git::GitLibrary;

use crate::environment::Environment;
use crate::error::CliError;
use crate::location;
use crate::output::Output;
use crate::porcelain;

/// Why the facts were not read: a refusal that ends the command, or a reason to leave them out
/// and still list the project.
enum Unread {
    Refused(CliError),
    LeftOut(String),
}

/// The facts of `templates` read at their pins, the library announced first as every command
/// that opens it does. `None` where there are none to give: no library at its location is
/// silent; a location that cannot be resolved, or a library that cannot be opened or read at
/// the pins, writes a note saying why. Only a version pin whose release moved or is gone is
/// refused, so the project is listed with its exit code whatever else its library is.
pub(super) fn read(
    templates: &[AppliedTemplate],
    environment: &Environment,
    output: &Output,
) -> Result<Option<ProjectVersions>, CliError> {
    match announced_facts(templates, environment, output) {
        Ok(facts) => Ok(facts),
        Err(Unread::LeftOut(reason)) => {
            write_left_out_note(&reason);
            Ok(None)
        }
        Err(Unread::Refused(error)) => Err(error),
    }
}

/// The facts of `templates` from the library at its location, announced before it is read;
/// `None` when there is no library there.
fn announced_facts(
    templates: &[AppliedTemplate],
    environment: &Environment,
    output: &Output,
) -> Result<Option<ProjectVersions>, Unread> {
    let location = location::resolve(environment).map_err(|error| left_out(&error))?;
    if !location.path.exists() {
        return Ok(None);
    }
    output
        .announce_library(&location)
        .map_err(Unread::Refused)?;
    versions_at_pins(&location.path, templates).map(Some)
}

fn versions_at_pins(path: &Path, templates: &[AppliedTemplate]) -> Result<ProjectVersions, Unread> {
    let library = GitLibrary::open(path).map_err(|error| left_out(&error))?;
    project_versions(Library::of(&library), templates).map_err(unread)
}

/// A released version never changes, so a pin whose release moved or is gone is refused; any
/// other failure of the library, listing the releases included, only leaves the facts out.
fn unread(error: ProjectVersionsError) -> Unread {
    match &error {
        ProjectVersionsError::Pin(PinError::Moved { .. } | PinError::Gone(_)) => {
            Unread::Refused(CliError::Failed(error.to_string()))
        }
        _ => left_out(&error),
    }
}

fn left_out(reason: &dyn Display) -> Unread {
    Unread::LeftOut(reason.to_string())
}

/// A note for people on stderr; nobody can act on a failure to print it.
fn write_left_out_note(reason: &str) {
    let _ = writeln!(std::io::stderr(), "note: version facts left out: {reason}");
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
