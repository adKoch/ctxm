//! The fragments a copy owns: read from the sources, placed under the new template's name.

use std::collections::BTreeMap;

use super::error::CopyError;
use super::plan::NewFragment;
use crate::library::{escaped, FlatEntry, Library, LibraryStore, OpenedOnce, ReadFrom, StoreError};

/// Where the copy keeps a fragment of a source: below the new template's name, so two copies (or
/// a copy and an original) never share a path unless the library already holds that path.
pub(super) fn owned_path(template: &str, fragment: &str) -> String {
    format!("{template}/{fragment}")
}

/// Every file of every fragment the entries use, once each, in path order, each read where its
/// entry says (`FlatEntry::read_from`). One path read at two states is copied once if the states
/// agree, and refused if they do not.
pub(super) fn copy_all(
    library: Library<'_>,
    template: &str,
    entries: &[FlatEntry],
) -> Result<Vec<NewFragment>, CopyError> {
    let mut opened = OpenedOnce::of(library);
    let mut copies: BTreeMap<String, NewFragment> = BTreeMap::new();
    for (fragment, read_from) in used(entries) {
        let store = opened.store(read_from)?;
        for copy in copy_fragment(store, template, fragment)? {
            keep_once(&mut copies, copy)?;
        }
    }
    Ok(copies.into_values().collect())
}

/// Each fragment path the entries use and where it is read, in path order, without repeats.
fn used(entries: &[FlatEntry]) -> Vec<(&str, &ReadFrom)> {
    let mut used: Vec<(&str, &ReadFrom)> = Vec::new();
    for entry in entries {
        let pair = (entry.fragment.as_str(), &entry.read_from);
        if !used.contains(&pair) {
            used.push(pair);
        }
    }
    used.sort_by_key(|(fragment, _)| *fragment);
    used
}

/// A file reached twice (a directory fragment and a file inside it are both used) is one file.
/// The same destination with other bytes or another mode cannot be copied faithfully and is
/// refused.
fn keep_once(
    copies: &mut BTreeMap<String, NewFragment>,
    copy: NewFragment,
) -> Result<(), CopyError> {
    match copies.get(&copy.path) {
        Some(held) if *held != copy => Err(CopyError::ConflictingFragment(copy.path)),
        Some(_) => Ok(()),
        None => {
            copies.insert(copy.path.clone(), copy);
            Ok(())
        }
    }
}

fn copy_fragment(
    store: &dyn LibraryStore,
    template: &str,
    fragment: &str,
) -> Result<Vec<NewFragment>, CopyError> {
    if let Some(bytes) = store.read_fragment(fragment)? {
        let source = source_file(store, fragment, bytes)?;
        return Ok(vec![new_fragment(template, source)]);
    }
    let files = store.list_fragment_files(fragment)?;
    if files.is_empty() {
        return Err(CopyError::NothingToCopy(fragment.to_string()));
    }
    files
        .iter()
        .map(|file| read_file(store, template, file))
        .collect()
}

fn read_file(
    store: &dyn LibraryStore,
    template: &str,
    file: &str,
) -> Result<NewFragment, CopyError> {
    let Some(bytes) = store.read_fragment(file)? else {
        let listed_but_gone = format!(
            "the fragment file \"{}\" was listed but cannot be read",
            escaped(file)
        );
        return Err(StoreError(listed_but_gone).into());
    };
    Ok(new_fragment(template, source_file(store, file, bytes)?))
}

/// A file of a source template as the store holds it.
struct SourceFile<'a> {
    path: &'a str,
    bytes: Vec<u8>,
    executable: bool,
}

fn source_file<'a>(
    store: &dyn LibraryStore,
    path: &'a str,
    bytes: Vec<u8>,
) -> Result<SourceFile<'a>, CopyError> {
    let executable = store.is_executable(path)?;
    Ok(SourceFile {
        path,
        bytes,
        executable,
    })
}

fn new_fragment(template: &str, source: SourceFile<'_>) -> NewFragment {
    NewFragment {
        path: owned_path(template, source.path),
        bytes: source.bytes,
        executable: source.executable,
    }
}

/// Refuses a copy that would land on something the library already holds.
pub(super) fn check_free(
    store: &dyn LibraryStore,
    fragments: &[NewFragment],
) -> Result<(), CopyError> {
    for fragment in fragments {
        if store.fragment_exists(&fragment.path)? {
            return Err(CopyError::FragmentExists(fragment.path.clone()));
        }
        check_no_file_on_the_way(store, &fragment.path)?;
    }
    Ok(())
}

/// A file where a folder is needed blocks the path just as well.
fn check_no_file_on_the_way(store: &dyn LibraryStore, path: &str) -> Result<(), CopyError> {
    for (index, _) in path.match_indices('/') {
        let folder = &path[..index];
        if store.read_fragment(folder)?.is_some() {
            return Err(CopyError::FragmentExists(folder.to_string()));
        }
    }
    Ok(())
}
