//! A plan of file changes that the port writes all or nothing (ADR-004).

use std::collections::BTreeSet;

use super::port::ProjectError;
use crate::library::check_relative;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAction {
    /// Create the file or replace its bytes; `executable` sets its executable bit.
    Write { bytes: Vec<u8>, executable: bool },
    /// Remove the file; one that is already gone is not an error.
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub action: FileAction,
}

impl FileChange {
    pub fn write(path: &str, bytes: Vec<u8>, executable: bool) -> Self {
        let action = FileAction::Write { bytes, executable };
        Self {
            path: path.to_string(),
            action,
        }
    }

    pub fn remove(path: &str) -> Self {
        let action = FileAction::Remove;
        Self {
            path: path.to_string(),
            action,
        }
    }
}

/// Changes whose paths are canonical, unique and do not need one path to be both a file and a
/// folder, so an adapter has nothing left to decide about the shape of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritePlan {
    changes: Vec<FileChange>,
}

impl WritePlan {
    pub fn new(changes: Vec<FileChange>) -> Result<Self, ProjectError> {
        check_paths(&changes)?;
        check_unique(&changes)?;
        check_no_file_is_a_folder(&changes)?;
        Ok(Self { changes })
    }

    pub fn changes(&self) -> &[FileChange] {
        &self.changes
    }
}

fn check_paths(changes: &[FileChange]) -> Result<(), ProjectError> {
    for change in changes {
        check_relative(&change.path).map_err(|problem| ProjectError::UnsafePath {
            path: change.path.clone(),
            problem,
        })?;
    }
    Ok(())
}

fn check_unique(changes: &[FileChange]) -> Result<(), ProjectError> {
    let mut seen = BTreeSet::new();
    for change in changes {
        if !seen.insert(change.path.as_str()) {
            return Err(ProjectError::DuplicatePath(change.path.clone()));
        }
    }
    Ok(())
}

fn check_no_file_is_a_folder(changes: &[FileChange]) -> Result<(), ProjectError> {
    let paths: Vec<&str> = changes.iter().map(|change| change.path.as_str()).collect();
    for path in &paths {
        let folder = format!("{path}/");
        if paths.iter().any(|other| other.starts_with(&folder)) {
            return Err(ProjectError::Overlap((*path).to_string()));
        }
    }
    Ok(())
}
