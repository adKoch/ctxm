//! The store as it would be if the new template linked its sources: flattening that template is
//! the definition of what a copy must contain.

use crate::library::{LibraryStore, StoreError};

pub(super) struct LinkingStore<'a> {
    inner: &'a dyn LibraryStore,
    name: &'a str,
    text: String,
}

impl<'a> LinkingStore<'a> {
    pub fn new(inner: &'a dyn LibraryStore, name: &'a str, sources: &[String]) -> Self {
        Self {
            inner,
            name,
            text: links_to(sources),
        }
    }
}

/// `template.toml` text with one link per source. A source name is written as a TOML string, so
/// no name can add keys or entries. A template composed by link is stored with exactly this text.
pub(super) fn links_to(sources: &[String]) -> String {
    let mut text = String::new();
    for source in sources {
        text.push_str("[[entry]]\nlink = ");
        text.push_str(&toml_string(source));
        text.push('\n');
    }
    text
}

fn toml_string(text: &str) -> String {
    toml_edit::Value::from(text).to_string()
}

impl LibraryStore for LinkingStore<'_> {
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
}
