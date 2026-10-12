//! An in-memory `ProjectFiles` for tests. It writes into its live map and restores a snapshot
//! when a step fails, the way the file-system adapter must (ADR-004); test support never lives
//! in product code.

use std::collections::{BTreeMap, BTreeSet};

use crate::history::{FileAction, FileChange, ProjectError, ProjectFile, ProjectFiles, WritePlan};
use crate::library::check_relative;

#[derive(Default)]
pub struct MemoryProject {
    files: BTreeMap<String, ProjectFile>,
    /// Every folder, as on disk: a write makes the folders of its file, and only a plan's
    /// `empty_folders` removes one, when nothing is in it.
    folders: BTreeSet<String>,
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

    /// An empty folder of the user's.
    pub fn with_folder(mut self, folder: &str) -> Self {
        self.make_folders(&format!("{folder}/"));
        self
    }

    /// The project's folders; those of `.ctxm/` are left out, as the adapter removes them when
    /// emptied (`project-fs-adapter.md`) and this double does not.
    pub fn folders(&self) -> Vec<&str> {
        let folders = self.folders.iter().map(String::as_str);
        folders
            .filter(|folder| !folder.starts_with(".ctxm"))
            .collect()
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
        self.make_folders(path);
        self.files
            .insert(path.to_string(), ProjectFile { bytes, executable });
    }

    fn make_folders(&mut self, path: &str) {
        let folders = path
            .match_indices('/')
            .map(|(at, _)| path[..at].to_string());
        self.folders.extend(folders);
    }

    fn remove_if_empty(&mut self, folder: &str) {
        let inside = format!("{folder}/");
        let holds_file = self.files.keys().any(|path| path.starts_with(&inside));
        let holds_folder = self.folders.iter().any(|other| other.starts_with(&inside));
        if !holds_file && !holds_folder {
            self.folders.remove(folder);
        }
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
        let is_folder = self.folders.contains(path);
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

    fn is_folder(&self, path: &str) -> Result<bool, ProjectError> {
        self.check_path(path)?;
        if self.files.contains_key(path) {
            return Err(ProjectError::NotAFile(path.to_string()));
        }
        Ok(self.folders.contains(path))
    }

    fn write_all(&mut self, plan: &WritePlan) -> Result<(), ProjectError> {
        for change in plan.changes() {
            self.check_path(&change.path)?;
        }
        let snapshot = (self.files.clone(), self.folders.clone());
        for change in plan.changes() {
            if let Err(error) = self.apply(change) {
                (self.files, self.folders) = snapshot;
                return Err(error);
            }
        }
        for folder in plan.empty_folders() {
            self.remove_if_empty(folder);
        }
        Ok(())
    }
}
