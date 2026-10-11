//! A throwaway project folder, with a way to compare it byte for byte before and after.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use ctxm_core::history::{FileChange, WritePlan};
use tempfile::TempDir;

use crate::ProjectDir;

/// What is on disk at one path.
#[derive(Debug, PartialEq, Eq)]
pub enum Entry {
    File { bytes: Vec<u8>, mode: u32 },
    Folder,
    Link(PathBuf),
}

pub struct TestProject {
    pub outside: TempDir,
    pub project: TempDir,
}

impl TestProject {
    pub fn new() -> Self {
        Self {
            outside: tempfile::tempdir().expect("outside folder"),
            project: tempfile::tempdir().expect("project folder"),
        }
    }

    pub fn adapter(&self) -> ProjectDir {
        ProjectDir::new(self.project.path())
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.project.path().join(relative)
    }

    pub fn put(&self, relative: &str, text: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, text).expect("file");
    }

    pub fn set_mode(&self, relative: &str, mode: u32) {
        let permissions = fs::Permissions::from_mode(mode);
        fs::set_permissions(self.path(relative), permissions).expect("mode");
    }

    pub fn mode(&self, relative: &str) -> u32 {
        fs::metadata(self.path(relative))
            .expect("file")
            .permissions()
            .mode()
            & 0o777
    }

    pub fn link(&self, relative: &str, target: &Path) {
        fs::create_dir_all(self.path(relative).parent().expect("parent")).expect("folders");
        symlink(target, self.path(relative)).expect("symlink");
    }

    pub fn text(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).expect("text")
    }

    pub fn exists(&self, relative: &str) -> bool {
        fs::symlink_metadata(self.path(relative)).is_ok()
    }

    pub fn snapshot(&self) -> BTreeMap<String, Entry> {
        let mut found = BTreeMap::new();
        collect(self.project.path(), self.project.path(), &mut found);
        found
    }
}

fn collect(root: &Path, folder: &Path, found: &mut BTreeMap<String, Entry>) {
    for item in fs::read_dir(folder).expect("read folder") {
        let path = item.expect("entry").path();
        let name = path.strip_prefix(root).expect("inside").to_string_lossy();
        let metadata = fs::symlink_metadata(&path).expect("lstat");
        let entry = entry_of(&path, &metadata);
        let is_folder = matches!(entry, Entry::Folder);
        found.insert(name.to_string(), entry);
        if is_folder {
            collect(root, &path, found);
        }
    }
}

fn entry_of(path: &Path, metadata: &fs::Metadata) -> Entry {
    if metadata.file_type().is_symlink() {
        return Entry::Link(fs::read_link(path).expect("link"));
    }
    if metadata.is_dir() {
        return Entry::Folder;
    }
    let mode = metadata.permissions().mode() & 0o777;
    Entry::File {
        bytes: fs::read(path).expect("bytes"),
        mode,
    }
}

pub fn plan(changes: Vec<FileChange>) -> WritePlan {
    WritePlan::new(changes).expect("a valid plan")
}

pub fn write(path: &str, text: &str) -> FileChange {
    FileChange::write(path, text.as_bytes().to_vec(), false)
}
