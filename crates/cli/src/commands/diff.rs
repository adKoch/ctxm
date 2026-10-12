//! `ctxm diff [--local | --incoming] [file]`: the local changes of managed files as a unified
//! diff, from what ctxm wrote to what is on disk (ADR-014 §2); with `--incoming`, what
//! `ctxm update` would change on disk. Reads only.

use ctxm_core::history::{History, ManagedFile};
use ctxm_core::library::escaped;
use ctxm_core::status::{compare, local_diff, Comparison, Current};
use ctxm_core::update::UpdatedFile;

use super::apply::question;
use super::status::{broken_history, managed_history, project};
use super::update;
use crate::cli::DiffArguments;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;

pub fn show(
    arguments: &DiffArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    if arguments.incoming {
        return show_incoming(arguments.file.as_deref(), environment, output);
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

/// What `ctxm update` would change on disk, from each file now to after the update: the diff
/// its question prints on `d`. Plans only, so nothing is written.
fn show_incoming(
    file: Option<&str>,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    let plan = update::incoming(environment, output)?;
    let files = plan.files();
    let shown = match file {
        None => files,
        Some(path) => one_incoming(files, path)?,
    };
    question::print_diff(shown, output)?;
    Ok(ExitStatus::Ok)
}

fn one_incoming<'a>(files: &'a [UpdatedFile], path: &str) -> Result<&'a [UpdatedFile], CliError> {
    match files.iter().position(|file| file.path == path) {
        Some(at) => Ok(&files[at..=at]),
        None => Err(CliError::Failed(format!(
            "`{}` is neither a file ctxm manages in this project nor a target of its template",
            escaped(path)
        ))),
    }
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
