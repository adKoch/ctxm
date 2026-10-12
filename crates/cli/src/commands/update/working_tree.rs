//! Whether a project has changes git has not committed, so `update --all` can warn before the
//! question (ADR-004 decision 8): an update over uncommitted work cannot be undone with git.
//! Read with git2, as the library is, so no git binary is needed (ADR-009).

use std::path::Path;

use git2::{ErrorCode, Repository, Status, StatusOptions};

/// What git says about the project folder.
#[derive(Debug, PartialEq, Eq)]
pub enum WorkingTree {
    /// Not inside a git working tree, or nothing to commit there.
    Committed,
    /// A tracked file under the folder is changed, staged, deleted or renamed. Untracked files do
    /// not count: a `.ctxm/` the user chose not to commit would warn on every project.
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
    let mut options = tracked_changes_under(folder, work_tree);
    let statuses = repository.statuses(Some(&mut options))?;
    Ok(statuses
        .iter()
        .any(|entry| entry.status() != Status::CURRENT))
}

/// Only the project's part of the working tree counts: a project can be a folder of a larger
/// repository.
fn tracked_changes_under(folder: &Path, work_tree: &Path) -> StatusOptions {
    let mut options = StatusOptions::new();
    options
        .include_untracked(false)
        .include_ignored(false)
        .exclude_submodules(true);
    let inside = folder.strip_prefix(work_tree).ok();
    if let Some(inside) = inside.filter(|inside| !inside.as_os_str().is_empty()) {
        options.pathspec(inside);
    }
    options
}

#[cfg(test)]
mod tests;
