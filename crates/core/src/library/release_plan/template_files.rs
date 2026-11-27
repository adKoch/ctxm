//! A template's own files at one state of the library: its `template.toml` and the fragment
//! files its entries name, a directory fragment's files one by one. Linked templates are not
//! its files: each has versions of its own.

use std::collections::BTreeMap;

use super::{FileState, TemplateFile};
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::TemplateName;
use crate::library::{LibraryError, LibraryStore, StoreError};

pub(super) type TemplateFiles = BTreeMap<TemplateFile, FileState>;

/// The text of the template's `template.toml`; refused when no local template has the name.
pub(super) fn read_manifest(
    store: &dyn LibraryStore,
    template: &TemplateName,
) -> Result<String, LibraryError> {
    let read = store.read_template(template.as_str())?;
    read.ok_or_else(|| LibraryError::UnknownTemplate {
        template: template.to_string(),
        linked_from: None,
    })
}

/// The template's files in `store`, its `template.toml` being `manifest`. A fragment the store
/// does not hold is not a file of it.
pub(super) fn files_of(
    store: &dyn LibraryStore,
    template: &TemplateName,
    manifest: &str,
) -> Result<TemplateFiles, LibraryError> {
    let parsed = Manifest::parse(template.as_str(), manifest)?;
    let text = FileState {
        bytes: manifest.as_bytes().to_vec(),
        executable: false,
    };
    let mut files = TemplateFiles::from([(TemplateFile::Manifest, text)]);
    for fragment in fragment_paths(&parsed) {
        files.extend(fragment_files(store, fragment)?);
    }
    Ok(files)
}

fn fragment_paths(manifest: &Manifest) -> impl Iterator<Item = &str> {
    manifest.items.iter().filter_map(|item| match item {
        Item::Fragment(fragment) => Some(fragment.fragment.as_str()),
        Item::Link(_) => None,
    })
}

fn fragment_files(
    store: &dyn LibraryStore,
    fragment: &str,
) -> Result<Vec<(TemplateFile, FileState)>, StoreError> {
    let mut files = Vec::new();
    for path in fragment_file_paths(store, fragment)? {
        if let Some(state) = read_file(store, &path)? {
            files.push((TemplateFile::Fragment(path), state));
        }
    }
    Ok(files)
}

/// The fragment's files: the files below a directory fragment, else the file itself.
pub(super) fn fragment_file_paths(
    store: &dyn LibraryStore,
    fragment: &str,
) -> Result<Vec<String>, StoreError> {
    let below = store.list_fragment_files(fragment)?;
    if below.is_empty() {
        return Ok(vec![fragment.to_string()]);
    }
    Ok(below)
}

/// The file's content and executable mark; `None` when the store does not hold it.
pub(super) fn read_file(
    store: &dyn LibraryStore,
    path: &str,
) -> Result<Option<FileState>, StoreError> {
    let Some(bytes) = store.read_fragment(path)? else {
        return Ok(None);
    };
    let executable = store.is_executable(path)?;
    Ok(Some(FileState { bytes, executable }))
}
