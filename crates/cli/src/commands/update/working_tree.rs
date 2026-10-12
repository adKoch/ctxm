//! Whether a project has changes git has not committed, so `update --all` can warn before the
//! question (ADR-004 decision 8): an update over uncommitted work cannot be undone with git.
//! Read with git2, as the library is, so no git binary is needed (ADR-009).

use std::path::Path;

use git2::{ErrorCode, Repository, Status, StatusEntry, StatusOptions};

/// A project's history folder: untracked files in it are the user's choice not to commit it.
const HISTORY_FOLDER: &str = ".ctxm";

/// What git says about the project folder.
#[derive(Debug, PartialEq, Eq)]
pub enum WorkingTree {
    /// Not inside a git working tree, or nothing to commit there.
    Committed,
    /// A file under the folder is changed, staged, deleted, renamed or untracked: git could not
    /// give it back after the update. Untracked files in a `.ctxm/` (the project's, or a nested
    /// project's) do not count: a `.ctxm/` the user chose not to commit would warn on every run.
    Uncommitted,
    /// Git could not answer; the reason, as git gives it.
    Unknown(String),
}

pub fn working_tree(folder: &Path) -> WorkingTree {
    match uncommitted_changes(folder) {
        Ok(true) => WorkingTree::Uncommitted,
        Ok(false) => WorkingTree::Committed,
        Err(error) => WorkingTree::Unknown(error.message().to_string()),
    }
}

fn uncommitted_changes(folder: &Path) -> Result<bool, git2::Error> {
    let repository = match Repository::discover(folder) {
        Ok(repository) => repository,
        Err(error) if error.code() == ErrorCode::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let Some(work_tree) = repository.workdir() else {
        return Ok(false);
    };
    let inside = folder.strip_prefix(work_tree).unwrap_or(Path::new(""));
    let mut options = changes_under(inside);
    let statuses = repository.statuses(Some(&mut options))?;
    Ok(statuses.iter().any(|entry| counts(&entry)))
}

/// Only the project's part of the working tree counts: a project can be a folder of a larger
/// repository. The folder is matched literally, as its name may hold `*`, `?` or `[`.
/// Untracked folders are listed file by file, so the files of a `.ctxm/` inside one are told
/// apart from the rest.
fn changes_under(inside: &Path) -> StatusOptions {
    let mut options = StatusOptions::new();
    options
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .exclude_submodules(true);
    if !inside.as_os_str().is_empty() {
        options.pathspec(inside).disable_pathspec_match(true);
    }
    options
}

/// Any change counts but an untracked file in a history folder. A path git cannot give as text
/// counts.
fn counts(entry: &StatusEntry) -> bool {
    match entry.status() {
        Status::CURRENT => false,
        Status::WT_NEW => !entry.path().is_some_and(in_history_folder),
        _ => true,
    }
}

fn in_history_folder(path: &str) -> bool {
    Path::new(path)
        .components()
        .any(|component| component.as_os_str() == HISTORY_FOLDER)
}

#[cfg(test)]
mod tests;
