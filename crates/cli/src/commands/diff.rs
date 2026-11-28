//! `ctxm diff [--local | --incoming | --original] [file]`: the local changes of managed files as
//! a unified diff, from what ctxm wrote to what is on disk (ADR-014 §2); with `--incoming`, what
//! `ctxm update` would change on disk; with `--original <file>`, the file's stored original
//! against the disk. Reads only.

mod arguments;

use ctxm_core::history::{read_base, History, ManagedFile, ProjectError};
use ctxm_core::library::escaped;
use ctxm_core::status::{compare, local_diff, Comparison, Current};
use ctxm_core::unapply::UnapplyError;
use ctxm_core::update::UpdatedFile;

use super::apply::question;
use super::status::{broken_history, managed_history, project};
use super::update;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::output::Output;
pub use arguments::DiffArguments;

pub fn show(
    arguments: &DiffArguments,
    environment: &Environment,
    output: &Output,
) -> Result<ExitStatus, CliError> {
    if arguments.incoming {
        return show_incoming(arguments.file.as_deref(), environment, output);
    }
    if let (true, Some(file)) = (arguments.original, &arguments.file) {
        return show_original(file, output);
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
    match files.iter().find(|file| file.path == path) {
        Some(file) => Ok(std::slice::from_ref(file)),
        None => Err(CliError::Failed(format!(
            "`{}` is neither a file ctxm manages in this project nor a target of its template",
            escaped(path)
        ))),
    }
}

/// The file's stored original (`a/<path>`) against the file on disk (`b/<path>`, or
/// `/dev/null`): what `ctxm unapply --take-original` would discard. Reads only.
fn show_original(file: &str, output: &Output) -> Result<ExitStatus, CliError> {
    let comparison = original_comparison(file)?;
    local_diff(&comparison)
        .iter()
        .try_for_each(|line| output.line(line))?;
    match &comparison.current {
        Current::Unreadable(problem) => Err(original_unreadable(problem)),
        _ => Ok(ExitStatus::Ok),
    }
}

fn original_unreadable(problem: &ProjectError) -> CliError {
    CliError::Failed(format!(
        "cannot show the file against its original: {problem}"
    ))
}

/// The comparison of what ctxm wrote with the disk, with the original in place of what ctxm
/// wrote. A file the apply created has none.
fn original_comparison(file: &str) -> Result<Comparison, CliError> {
    let project = project();
    let history = managed_history(&project)?;
    let managed = managed_file(&history, file)?;
    let original = read_base(&project, managed).map_err(broken_history)?;
    let original = original.ok_or_else(|| no_original(file))?;
    let comparison = compare(&project, managed).map_err(broken_history)?;
    Ok(Comparison {
        rendered: original,
        ..comparison
    })
}

fn no_original(file: &str) -> CliError {
    CliError::Failed(UnapplyError::NoOriginal(file.to_string()).to_string())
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
    match file {
        Some(path) => Ok(vec![managed_file(history, path)?]),
        None => Ok(history.files.iter().collect()),
    }
}

fn managed_file<'a>(history: &'a History, path: &str) -> Result<&'a ManagedFile, CliError> {
    history.file(path).ok_or_else(|| {
        CliError::Failed(format!(
            "`{}` is not a file ctxm manages in this project",
            escaped(path)
        ))
    })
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
