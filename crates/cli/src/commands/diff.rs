//! `ctxm diff [--local] [file]`: the local changes of managed files as a unified diff, from what
//! ctxm wrote to what is on disk (ADR-014 §2). `--incoming` belongs to `ctxm update` (TSK-015).
//! Reads only.

use ctxm_core::history::{History, ManagedFile};
use ctxm_core::library::escaped;
use ctxm_core::status::{compare, local_diff, Comparison, Current};

use super::status::{broken_history, managed_history, project};
use crate::cli::DiffArguments;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn show(arguments: &DiffArguments, output: &Output) -> Result<ExitStatus, CliError> {
    if arguments.incoming {
        return Err(incoming_not_available());
    }
    let comparisons = read_comparisons(arguments.file.as_deref())?;
    for comparison in &comparisons {
        local_diff(comparison)
            .iter()
            .try_for_each(|line| output.line(line))?;
    }
    check_all_readable(&comparisons)?;
    Ok(ExitStatus::Ok)
}

fn incoming_not_available() -> CliError {
    CliError::Failed(
        "`diff --incoming` (what an update would bring) is not available yet: it comes with \
         `ctxm update`"
            .to_string(),
    )
}

/// Every comparison is read before anything is printed, so a broken history (a missing
/// `rendered` copy) is reported alone, not after part of the diff.
fn read_comparisons(file: Option<&str>) -> Result<Vec<Comparison>, CliError> {
    let project = project();
    let history = managed_history(&project)?;
    selected(&history, file)?
        .into_iter()
        .map(|managed| compare(&project, managed).map_err(broken_history))
        .collect()
}

fn selected<'a>(
    history: &'a History,
    file: Option<&str>,
) -> Result<Vec<&'a ManagedFile>, CliError> {
    let Some(path) = file else {
        return Ok(history.files.iter().collect());
    };
    match history.file(path) {
        Some(managed) => Ok(vec![managed]),
        None => Err(CliError::Failed(format!(
            "`{}` is not a file ctxm manages in this project",
            escaped(path)
        ))),
    }
}

/// A file that cannot be read (a symlink, which is never followed, a folder, or a file the user
/// may not read) has no diff to show; the command says so and fails instead of looking clean.
fn check_all_readable(comparisons: &[Comparison]) -> Result<(), CliError> {
    let problems: Vec<String> = comparisons
        .iter()
        .filter_map(|comparison| match &comparison.current {
            Current::Unreadable(problem) => Some(problem.to_string()),
            _ => None,
        })
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    Err(CliError::Failed(format!(
        "cannot show the changes of every file: {}",
        problems.join("; ")
    )))
}
