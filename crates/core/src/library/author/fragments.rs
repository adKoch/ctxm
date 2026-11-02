//! Which written fragments a save stores, and where it may store them: a new template only on free
//! paths, an edit also over the files it uses alone (ADR-019 §1, §3).

use std::collections::BTreeMap;

use super::resolve::fragment_paths;
use super::usage::{covers, folders_and_self, Usage};
use super::{AuthorError, AuthorKind};
use crate::library::{LibraryStore, Manifest, NewFragment};

/// The library and the authored template's stored state, against which written fragments are
/// placed.
pub(super) struct Placing<'a> {
    pub store: &'a dyn LibraryStore,
    pub kind: AuthorKind,
    pub current: &'a Manifest,
    pub usage: &'a Usage,
}

impl Placing<'_> {
    /// The written fragments whose bytes or mode differ from the library's, in path order.
    pub fn writes(
        &self,
        own: &BTreeMap<String, NewFragment>,
    ) -> Result<Vec<NewFragment>, AuthorError> {
        check_no_overlap(own)?;
        let mut writes = Vec::new();
        for fragment in own.values() {
            if self.is_change(fragment)? {
                writes.push(fragment.clone());
            }
        }
        Ok(writes)
    }

    fn is_change(&self, fragment: &NewFragment) -> Result<bool, AuthorError> {
        let path = &fragment.path;
        if let Some(bytes) = self.store.read_fragment(path)? {
            let executable = self.store.is_executable(path)?;
            let changed = bytes != fragment.bytes || executable != fragment.executable;
            if changed {
                self.check_replaceable(path)?;
            }
            return Ok(changed);
        }
        if self.store.fragment_exists(path)? {
            return Err(AuthorError::FragmentExists(path.clone()));
        }
        self.check_no_file_on_the_way(path)?;
        self.check_not_shared(path)?;
        Ok(true)
    }

    /// An existing file is changed only by an edit of the template that uses it, and only when no
    /// other template uses it too.
    fn check_replaceable(&self, path: &str) -> Result<(), AuthorError> {
        let used_here = fragment_paths(self.current).any(|used| covers(used, path));
        if self.kind == AuthorKind::New || !used_here {
            return Err(AuthorError::FragmentExists(path.to_string()));
        }
        self.check_not_shared(path)
    }

    /// A file another template uses, or a new file inside a directory fragment another template
    /// uses, would change that template silently (ADR-003, ADR-019 §1).
    fn check_not_shared(&self, path: &str) -> Result<(), AuthorError> {
        match self.usage.user_of(path) {
            Some(template) => Err(AuthorError::SharedFragment {
                path: path.to_string(),
                template: template.to_string(),
            }),
            None => Ok(()),
        }
    }

    /// A file where a folder is needed blocks the path just as well.
    fn check_no_file_on_the_way(&self, path: &str) -> Result<(), AuthorError> {
        for folder in folders_and_self(path).filter(|folder| *folder != path) {
            if self.store.read_fragment(folder)?.is_some() {
                return Err(AuthorError::FragmentExists(folder.to_string()));
            }
        }
        Ok(())
    }
}

fn check_no_overlap(own: &BTreeMap<String, NewFragment>) -> Result<(), AuthorError> {
    for file in own.keys() {
        let folders = folders_and_self(file).filter(|folder| folder != file);
        if let Some(folder) = folders.into_iter().find(|folder| own.contains_key(*folder)) {
            return Err(AuthorError::OverlappingFragments {
                file: file.clone(),
                folder: folder.to_string(),
            });
        }
    }
    Ok(())
}
