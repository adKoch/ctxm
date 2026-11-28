//! A template's own files at one state of the library: its `template.toml` and the fragment
//! files its entries name, a directory fragment's files one by one. Linked templates are not
//! its files: each has versions of its own.

use std::collections::BTreeMap;

use super::{FileState, TemplateFile};
use crate::library::landing::landings;
use crate::library::manifest::{FragmentItem, Item, Manifest};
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
    for fragment in fragments(&parsed) {
        files.extend(fragment_files(store, fragment)?);
    }
    Ok(files)
}

fn fragments(manifest: &Manifest) -> impl Iterator<Item = &FragmentItem> {
    manifest.items.iter().filter_map(|item| match item {
        Item::Fragment(fragment) => Some(fragment),
        Item::Link(_) => None,
    })
}

/// The fragment's files, the files below a directory fragment one by one, each with its
/// content and executable mark.
fn fragment_files(
    store: &dyn LibraryStore,
    fragment: &FragmentItem,
) -> Result<Vec<(TemplateFile, FileState)>, StoreError> {
    let mut files = Vec::new();
    for landing in landings(store, fragment)? {
        let executable = store.is_executable(&landing.file)?;
        let state = FileState {
            bytes: landing.bytes,
            executable,
        };
        files.push((TemplateFile::Fragment(landing.file), state));
    }
    Ok(files)
}
