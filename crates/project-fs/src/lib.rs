//! The project file-system adapter (ADR-002, ADR-004, ADR-008): implements the core's
//! `ProjectFiles` over a project folder. A plan is written all or nothing, through temporary
//! files and renames with a rollback (`transaction.rs`), and nothing is ever read, written or
//! removed through a symlink, the last component included (`walk.rs`).

mod error;
mod folders;
mod identity;
mod mode;
mod stage;
mod transaction;
mod undo;
mod validate;
mod walk;

#[cfg(all(test, unix))]
mod tests;

use std::fs;
use std::path::PathBuf;

use ctxm_core::history::{ProjectError, ProjectFile, ProjectFiles, WritePlan};
use ctxm_core::library::check_relative;

use crate::error::{as_read, unreadable};
use crate::mode::is_executable;
use crate::transaction::{rename_file, Transaction};
use crate::undo::Rename;
use crate::validate::validate;
use crate::walk::{inspect, Found};

/// A project folder on disk. `root` is the project, already a real folder: the adapter checks
/// every path below it, not the root itself.
pub struct ProjectDir {
    root: PathBuf,
    rename: Rename,
}

impl ProjectDir {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            rename: Box::new(rename_file),
        }
    }

    /// Replaces the rename, so that a test can make a step fail.
    #[cfg(all(test, unix))]
    fn with_rename(mut self, rename: Rename) -> Self {
        self.rename = rename;
        self
    }
}

impl ProjectFiles for ProjectDir {
    fn read(&self, path: &str) -> Result<Option<ProjectFile>, ProjectError> {
        check_path(path)?;
        match inspect(&self.root, path).map_err(as_read)? {
            Found::Missing => Ok(None),
            Found::File(metadata) => {
                let bytes = fs::read(self.root.join(path)).map_err(|e| unreadable(path, &e))?;
                let executable = is_executable(&metadata);
                Ok(Some(ProjectFile { bytes, executable }))
            }
        }
    }

    fn is_folder(&self, path: &str) -> Result<bool, ProjectError> {
        check_path(path)?;
        walk::is_folder(&self.root, path).map_err(as_read)
    }

    fn write_all(&mut self, plan: &WritePlan) -> Result<(), ProjectError> {
        validate(&self.root, plan)?;
        Transaction::new(&self.root, &self.rename).run(plan)
    }
}

fn check_path(path: &str) -> Result<(), ProjectError> {
    check_relative(path).map_err(|problem| ProjectError::UnsafePath {
        path: path.to_string(),
        problem,
    })
}
