//! A store with one template's `template.toml` text replaced: flattening that template there
//! checks it as every later read of it will, before it is stored or released.

use super::{LibraryStore, StoreError};

pub(super) struct TemplateOverlay<'a> {
    inner: &'a dyn LibraryStore,
    name: &'a str,
    text: String,
}

impl<'a> TemplateOverlay<'a> {
    pub fn new(inner: &'a dyn LibraryStore, name: &'a str, text: String) -> Self {
        Self { inner, name, text }
    }
}

impl LibraryStore for TemplateOverlay<'_> {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        if name == self.name {
            return Ok(Some(self.text.clone()));
        }
        self.inner.read_template(name)
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        self.inner.fragment_exists(path)
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.inner.read_fragment(path)
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        self.inner.is_executable(path)
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        self.inner.list_fragment_files(directory)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        self.inner.list_templates()
    }

    fn read_preset(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.inner.read_preset(name)
    }

    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        self.inner.list_presets()
    }
}
