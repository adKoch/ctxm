//! The store as it would be after the save: flattening the planned template there checks it as
//! every later read will (paths, merge types, duplicates, fragments, links, cycles).

use std::collections::BTreeMap;

use super::usage::covers;
use crate::library::{LibraryStore, NewFragment, StoreError};

pub(super) struct PlannedStore<'a> {
    pub inner: &'a dyn LibraryStore,
    pub template: &'a str,
    pub manifest: &'a str,
    pub own: &'a BTreeMap<String, NewFragment>,
}

impl LibraryStore for PlannedStore<'_> {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        if name == self.template {
            return Ok(Some(self.manifest.to_string()));
        }
        self.inner.read_template(name)
    }

    /// A written file, or a folder holding one, exists once the save is stored.
    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        if self.own.keys().any(|written| covers(path, written)) {
            return Ok(true);
        }
        self.inner.fragment_exists(path)
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        match self.own.get(path) {
            Some(written) => Ok(Some(written.bytes.clone())),
            None => self.inner.read_fragment(path),
        }
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        match self.own.get(path) {
            Some(written) => Ok(written.executable),
            None => self.inner.is_executable(path),
        }
    }

    /// A file written below a directory fragment lands with it, so it is listed too.
    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        let mut files = self.inner.list_fragment_files(directory)?;
        let below = |written: &&String| *written != directory && covers(directory, written);
        files.extend(self.own.keys().filter(below).cloned());
        files.sort();
        files.dedup();
        Ok(files)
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
