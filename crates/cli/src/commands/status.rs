//! `ctxm status`: which managed files are conflicted, and which the user changed since ctxm
//! wrote them (ADR-014 §2). Reads only; the project is the current directory (after `-C`).
//! Exits 2 while a conflict is left. Beside them it warns of the versions the templates are at
//! (REQ-010 f, g), read against the library when there is one.

use ctxm_core::history::{load_history, AppliedTemplate, History, HistoryError, ManagedFile};
use ctxm_core::library::{escaped, OWN_LAYER};
use ctxm_core::status::{project_status, FileState, FileStatus, ProjectStatus, ProjectVersions};
use ctxm_project_fs::ProjectDir;

use super::apply::review::named_at_pin;
use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

mod versions;

/// The project's own layer, for people (REQ-009 §2a.7); the lock and porcelain write `.`. The
/// one name `status`, `apply` and `draft` use.
pub(super) const OWN: &str = "the project's own";

pub fn show(environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let status = project_status(&project()).map_err(broken_history)?;
    let status = status.ok_or_else(not_managed)?;
    let facts = versions::read(&status.templates, environment, output)?;
    if output.is_porcelain() {
        print_records(&status, facts.as_ref(), output)?;
    } else {
        print_summary(&status, facts.as_ref(), output)?;
    }
    Ok(conflicts_status(status.conflicted_files()))
}

/// Exit code 2 while any conflict is left (ADR-014), else 0.
pub(super) fn conflicts_status(conflicted: usize) -> ExitStatus {
    if conflicted > 0 {
        ExitStatus::Conflicts
    } else {
        ExitStatus::Ok
    }
}

/// The project in the current directory, read through the adapter that never follows a symlink.
pub(super) fn project() -> ProjectDir {
    ProjectDir::new(".")
}

/// The project's history; a folder without one is not managed by ctxm.
pub(super) fn managed_history(project: &ProjectDir) -> Result<History, CliError> {
    load_history(project)
        .map_err(broken_history)?
        .ok_or_else(not_managed)
}

pub(super) fn broken_history(error: HistoryError) -> CliError {
    CliError::Failed(error.to_string())
}

pub(super) fn not_managed() -> CliError {
    let folder =
        std::env::current_dir().map_or_else(|_| "this folder".to_string(), |at| shown(&at));
    CliError::Failed(format!(
        "{folder} is not managed by ctxm: it has no .ctxm/ctxm.lock"
    ))
}

fn print_records(
    status: &ProjectStatus,
    facts: Option<&ProjectVersions>,
    output: &Output,
) -> Result<(), CliError> {
    for template in &status.templates {
        output.line(&porcelain::applied(template))?;
    }
    if let Some(facts) = facts {
        versions::print_records(facts, output)?;
    }
    for file in &status.files {
        output.line(&porcelain::managed_file(file))?;
    }
    Ok(())
}

fn print_summary(
    status: &ProjectStatus,
    facts: Option<&ProjectVersions>,
    output: &Output,
) -> Result<(), CliError> {
    for template in &status.templates {
        output.line(&output.stdout_style().bold(&applied(template)))?;
    }
    if let Some(facts) = facts {
        versions::print_summary(facts, output)?;
    }
    let files = status.files.iter().map(|file| &file.file);
    let several = status.templates.len() > 1 || has_own_layer(files);
    for file in &status.files {
        let shown = if several {
            path_with_templates(&file.file)
        } else {
            escaped(&file.file.path)
        };
        output.line(&summary_line(file, &shown))?;
    }
    Ok(())
}

fn applied(template: &AppliedTemplate) -> String {
    format!(
        "template {} (commit {}, source {})",
        named_at_pin(template),
        escaped(template.pin.commit()),
        escaped(&template.source)
    )
}

/// `CLAUDE.md (game-code, nix)`: in a project with several templates, or with its own layer, the
/// ones the file belongs to, in the order they were applied, and the project's own last
/// (REQ-009 §2a.5, §2a.7).
fn path_with_templates(file: &ManagedFile) -> String {
    let names: Vec<String> = file
        .templates
        .iter()
        .map(|name| writer_named(name))
        .collect();
    format!("{} ({})", escaped(&file.path), names.join(", "))
}

/// Whether any of the files is written by the project's own layer.
pub(super) fn has_own_layer<'a>(mut files: impl Iterator<Item = &'a ManagedFile>) -> bool {
    files.any(|file| file.belongs_to(OWN_LAYER))
}

/// One writer of a file for people: a template's name, escaped, or the project's own layer in
/// words, never the lock's `.` (REQ-009 §2a.7).
pub(super) fn writer_named(name: &str) -> String {
    if name == OWN_LAYER {
        return OWN.to_string();
    }
    escaped(name)
}

/// `modified   CLAUDE.md`, with the path as `shown`; an unreadable file also says why.
fn summary_line(file: &FileStatus, shown: &str) -> String {
    let line = format!("{:<10} {shown}", file.state.name());
    match &file.state {
        FileState::Unreadable(problem) => format!("{line}: {problem}"),
        _ => line,
    }
}
