//! An in-memory `ProjectFiles` for tests. It writes into its live map and restores a snapshot
//! when a step fails, the way the file-system adapter must (ADR-004); test support never lives
//! in product code.

use std::collections::{BTreeMap, BTreeSet};

use crate::history::{FileAction, FileChange, ProjectError, ProjectFile, ProjectFiles, WritePlan};
use crate::library::check_relative;

#[derive(Default)]
pub struct MemoryProject {
    files: BTreeMap<String, ProjectFile>,
    /// Paths a write fails on, like a read-only file.
    read_only: BTreeSet<String>,
    /// Symlinks (a folder or a file), whether they lead outside the project or stay inside.
    symlinks: BTreeSet<String>,
}

impl MemoryProject {
    pub fn with_file(mut self, path: &str, bytes: &str) -> Self {
        self.put(path, bytes.as_bytes().to_vec(), false);
        self
    }

    pub fn with_read_only(mut self, path: &str) -> Self {
        self.read_only.insert(path.to_string());
        self
    }

    pub fn with_symlink(mut self, link: &str) -> Self {
        self.symlinks.insert(link.to_string());
        self
    }

    pub fn text(&self, path: &str) -> Option<String> {
        let file = self.files.get(path)?;
        Some(String::from_utf8(file.bytes.clone()).unwrap())
    }

    pub fn is_executable(&self, path: &str) -> bool {
        self.files.get(path).is_some_and(|file| file.executable)
    }

    pub fn paths(&self) -> Vec<&str> {
        self.files.keys().map(String::as_str).collect()
    }

    fn put(&mut self, path: &str, bytes: Vec<u8>, executable: bool) {
        self.files
            .insert(path.to_string(), ProjectFile { bytes, executable });
    }

    fn check_path(&self, path: &str) -> Result<(), ProjectError> {
        check_relative(path).map_err(|problem| ProjectError::UnsafePath {
            path: path.to_string(),
            problem,
        })?;
        let is_link_or_below = self
            .symlinks
            .iter()
            .any(|link| path == link || path.starts_with(&format!("{link}/")));
        if is_link_or_below {
            return Err(ProjectError::ThroughSymlink(path.to_string()));
        }
        Ok(())
    }

    fn check_place(&self, path: &str) -> Result<(), ProjectError> {
        let folder = format!("{path}/");
        let is_folder = self.files.keys().any(|other| other.starts_with(&folder));
        let under_file = path
            .match_indices('/')
            .any(|(at, _)| self.files.contains_key(&path[..at]));
        if is_folder || under_file {
            return Err(ProjectError::NotAFile(path.to_string()));
        }
        Ok(())
    }

    fn apply(&mut self, change: &FileChange) -> Result<(), ProjectError> {
        let path = change.path.as_str();
        self.check_place(path)?;
        if self.read_only.contains(path) {
            let message = "permission denied".to_string();
            return Err(ProjectError::Failed {
                path: path.to_string(),
                message,
            });
        }
        match &change.action {
            // As the file-system adapter must: a write never clears a bit unless the change
            // says so (`write-refusals.md`).
            FileAction::Write { bytes, executable } => {
                let kept = self.is_executable(path) && !change.clears_executable();
                self.put(path, bytes.clone(), *executable || kept);
            }
            FileAction::Remove => {
                self.files.remove(path);
            }
        }
        Ok(())
    }
}

impl ProjectFiles for MemoryProject {
    fn read(&self, path: &str) -> Result<Option<ProjectFile>, ProjectError> {
        self.check_path(path)?;
        self.check_place(path)?;
        Ok(self.files.get(path).cloned())
    }

    fn write_all(&mut self, plan: &WritePlan) -> Result<(), ProjectError> {
        for change in plan.changes() {
            self.check_path(&change.path)?;
        }
        let snapshot = self.files.clone();
        for change in plan.changes() {
            if let Err(error) = self.apply(change) {
                self.files = snapshot;
                return Err(error);
            }
        }
        Ok(())
    }
}
