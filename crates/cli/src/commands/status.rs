//! `ctxm status`: which managed files are conflicted, and which the user changed since ctxm
//! wrote them (ADR-014 §2). Reads only; the project is the current directory (after `-C`).
//! Exits 2 while a conflict is left.

use ctxm_core::history::{load_history, AppliedTemplate, History, HistoryError, ManagedFile};
use ctxm_core::library::escaped;
use ctxm_core::status::{project_status, FileState, FileStatus, ProjectStatus};
use ctxm_project_fs::ProjectDir;

use crate::error::{shown, CliError};
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

pub fn show(output: &Output) -> Result<ExitStatus, CliError> {
    let status = project_status(&project()).map_err(broken_history)?;
    let status = status.ok_or_else(not_managed)?;
    if output.is_porcelain() {
        print_records(&status, output)?;
    } else {
        print_summary(&status, output)?;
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

fn print_records(status: &ProjectStatus, output: &Output) -> Result<(), CliError> {
    for template in &status.templates {
        output.line(&porcelain::applied(template))?;
    }
    for file in &status.files {
        output.line(&porcelain::managed_file(file))?;
    }
    Ok(())
}

fn print_summary(status: &ProjectStatus, output: &Output) -> Result<(), CliError> {
    for template in &status.templates {
        output.line(&output.stdout_style().bold(&applied(template)))?;
    }
    let several = status.templates.len() > 1;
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
        escaped(&template.name),
        escaped(&template.commit),
        escaped(&template.source)
    )
}

/// `CLAUDE.md (game-code, nix)`: in a project with several templates, the ones the file belongs
/// to, in the order they were applied (REQ-009 §2a.5).
fn path_with_templates(file: &ManagedFile) -> String {
    let names: Vec<String> = file.templates.iter().map(|name| escaped(name)).collect();
    format!("{} ({})", escaped(&file.path), names.join(", "))
}

/// `modified   CLAUDE.md`, with the path as `shown`; an unreadable file also says why.
fn summary_line(file: &FileStatus, shown: &str) -> String {
    let line = format!("{:<10} {shown}", file.state.name());
    match &file.state {
        FileState::Unreadable(problem) => format!("{line}: {problem}"),
        _ => line,
    }
}
