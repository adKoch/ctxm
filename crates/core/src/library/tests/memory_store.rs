//! Test support: an in-memory `LibraryStore`, built by hand or from the fixture library.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::library::{LibraryStore, StoreError};

#[derive(Default)]
pub struct MemoryStore {
    templates: HashMap<String, String>,
    fragments: HashSet<String>,
}

impl MemoryStore {
    pub fn with_template(mut self, name: &str, text: &str) -> Self {
        self.templates.insert(name.to_string(), text.to_string());
        self
    }

    pub fn with_fragment(mut self, path: &str) -> Self {
        self.fragments.insert(path.to_string());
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
            }
            self.fragments.insert(name);
        }
    }
}

impl LibraryStore for MemoryStore {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        Ok(self.templates.get(name).cloned())
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        Ok(self.fragments.contains(path))
    }
}
