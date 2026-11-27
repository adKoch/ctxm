//! The library as it is now with the template's `template.toml` as released: flattening the
//! template there checks the release as every later read of it will (entries, fragments, links
//! and their versions, cycles).

use crate::library::flatten::flatten;
use crate::library::handle::Library;
use crate::library::releases::TemplateName;
use crate::library::{LibraryError, LibraryStore, StoreError};

/// Refuses a released template that does not flatten, with flattening's own refusal.
pub(super) fn check_flattens(
    library: Library<'_>,
    template: &TemplateName,
    manifest: &str,
) -> Result<(), LibraryError> {
    let released = ReleasedStore {
        inner: library.store,
        template: template.as_str(),
        manifest,
    };
    flatten(library.over(&released), template.as_str()).map(|_| ())
}

struct ReleasedStore<'a> {
    inner: &'a dyn LibraryStore,
    template: &'a str,
    manifest: &'a str,
}

impl LibraryStore for ReleasedStore<'_> {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        if name == self.template {
            return Ok(Some(self.manifest.to_string()));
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
}
