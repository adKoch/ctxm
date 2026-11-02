//! The fragment files an edit removes: own fragments (under the template's folder) that no entry
//! uses any more and no other template uses (ADR-019 §3). Files elsewhere stay where they are.

use std::collections::BTreeSet;

use super::resolve::{fragment_paths, own_path};
use super::usage::{covers, Usage};
use crate::library::{LibraryStore, Manifest, StoreError};

/// The template's stored state, its planned entries and the library around it.
pub(super) struct Removing<'a> {
    pub store: &'a dyn LibraryStore,
    pub template: &'a str,
    pub current: &'a Manifest,
    pub planned: &'a Manifest,
    pub usage: &'a Usage,
}

impl Removing<'_> {
    /// Every removed file, sorted; a dropped directory fragment is listed file by file.
    pub fn removals(&self) -> Result<Vec<String>, StoreError> {
        let mut removed = BTreeSet::new();
        for dropped in self.dropped_own_fragments() {
            let files = self.files_of(dropped)?;
            removed.extend(files.into_iter().filter(|file| self.is_unused(file)));
        }
        Ok(removed.into_iter().collect())
    }

    fn dropped_own_fragments(&self) -> impl Iterator<Item = &str> {
        let folder = own_path(self.template, "");
        let kept: BTreeSet<&str> = fragment_paths(self.planned).collect();
        fragment_paths(self.current)
            .filter(move |path| path.starts_with(&folder) && !kept.contains(path))
    }

    fn files_of(&self, fragment: &str) -> Result<Vec<String>, StoreError> {
        match self.store.read_fragment(fragment)? {
            Some(_) => Ok(vec![fragment.to_string()]),
            None => self.store.list_fragment_files(fragment),
        }
    }

    fn is_unused(&self, file: &str) -> bool {
        let planned_uses = fragment_paths(self.planned).any(|path| covers(path, file));
        !planned_uses && self.usage.user_of(file).is_none()
    }
}
