//! Test support: an in-memory `LibraryStore` with no past (a `ReleaseStore` with no release),
//! built by hand or from the fixture library.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::library::{
    AllReleases, LibraryAtCommit, LibraryStore, OpenCommitError, Release, ReleaseStore, StoreError,
};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MemoryStore {
    templates: HashMap<String, String>,
    presets: HashMap<String, String>,
    /// File fragments hold their bytes; a directory holds `None`.
    fragments: HashMap<String, Option<Vec<u8>>>,
    executables: HashSet<String>,
    /// Files that are listed in their directory but cannot be read.
    unreadable: HashSet<String>,
}

impl MemoryStore {
    pub fn with_template(mut self, name: &str, text: &str) -> Self {
        self.templates.insert(name.to_string(), text.to_string());
        self
    }

    pub fn with_preset(mut self, name: &str, text: &str) -> Self {
        self.presets.insert(name.to_string(), text.to_string());
        self
    }

    pub fn with_fragment(mut self, path: &str) -> Self {
        self.fragments.insert(path.to_string(), Some(Vec::new()));
        self
    }

    pub fn with_directory(mut self, path: &str) -> Self {
        self.fragments.insert(path.to_string(), None);
        self
    }

    pub fn with_fragment_bytes(mut self, path: &str, bytes: &[u8]) -> Self {
        self.fragments
            .insert(path.to_string(), Some(bytes.to_vec()));
        self
    }

    /// Keeps a file fragment in its directory's listing but makes reading it find nothing.
    pub fn with_unreadable(mut self, path: &str) -> Self {
        self.unreadable.insert(path.to_string());
        self
    }

    /// Marks a file fragment executable.
    pub fn with_executable(mut self, path: &str) -> Self {
        self.executables.insert(path.to_string());
        self
    }

    /// The fixture library under `tests/fixtures/library/` (`templates/<name>/template.toml`,
    /// `fragments/<path>`).
    pub fn from_fixtures() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/library");
        let mut store = Self::default();
        store.load_templates(&root.join("templates"));
        store.load_fragments(&root.join("fragments"), "");
        store
    }

    fn load_templates(&mut self, folder: &Path) {
        for entry in fs::read_dir(folder).expect("fixture templates") {
            let path = entry.expect("fixture entry").path();
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .to_string();
            let text = fs::read_to_string(path.join("template.toml")).expect("template.toml");
            self.templates.insert(name, text);
        }
    }

    fn load_fragments(&mut self, folder: &Path, prefix: &str) {
        for entry in fs::read_dir(folder).expect("fixture fragments") {
            let path = entry.expect("fixture entry").path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_string_lossy());
            if path.is_dir() {
                self.load_fragments(&path, &format!("{name}/"));
                self.fragments.insert(name, None);
            } else {
                self.fragments
                    .insert(name, Some(fs::read(&path).expect("fixture fragment")));
            }
        }
    }
}

impl LibraryStore for MemoryStore {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        Ok(self.templates.get(name).cloned())
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        Ok(self.fragments.contains_key(path))
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        if self.unreadable.contains(path) {
            return Ok(None);
        }
        Ok(self.fragments.get(path).cloned().flatten())
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        Ok(self.executables.contains(path))
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        let prefix = format!("{directory}/");
        let mut files: Vec<String> = self
            .fragments
            .iter()
            .filter(|(path, bytes)| path.starts_with(&prefix) && bytes.is_some())
            .map(|(path, _)| path.clone())
            .collect();
        files.sort();
        Ok(files)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        let mut names: Vec<String> = self.templates.keys().cloned().collect();
        names.sort();
        Ok(names)
    }

    fn read_preset(&self, name: &str) -> Result<Option<String>, StoreError> {
        Ok(self.presets.get(name).cloned())
    }

    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        let mut names: Vec<String> = self.presets.keys().cloned().collect();
        names.sort();
        Ok(names)
    }
}

/// A store with no past: it has no release and no commit.
impl ReleaseStore for MemoryStore {
    fn list_releases(&self, _template: &str) -> Result<Vec<Release>, StoreError> {
        Ok(Vec::new())
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        Ok(AllReleases::default())
    }

    fn open_commit(&self, _commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        Ok(None)
    }
}
