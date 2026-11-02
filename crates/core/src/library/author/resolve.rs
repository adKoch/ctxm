//! The authored entries as `template.toml` items: written content placed under the template's own
//! folder (ADR-019 §1), kept fragments checked against what the template uses now.

use std::collections::BTreeMap;

use super::request::{AuthoredEntry, AuthoredFile, FragmentSource, WrittenFragment};
use super::AuthorError;
use crate::library::paths::{check_storable, PathProblem};
use crate::library::{EntryProblem, FragmentItem, Item, LibraryError, Manifest, NewFragment};

/// Every entry as it will be stored, and the written fragments by their path below
/// `local/fragments/`.
pub(super) struct Resolution {
    pub items: Vec<Item>,
    pub own: BTreeMap<String, NewFragment>,
}

/// Resolves the entries of template `template`, whose stored manifest is `current`.
pub(super) struct Resolver<'a> {
    pub template: &'a str,
    pub current: &'a Manifest,
}

impl Resolver<'_> {
    pub fn resolve(&self, entries: &[AuthoredEntry]) -> Result<Resolution, AuthorError> {
        let mut resolution = Resolution {
            items: Vec::new(),
            own: BTreeMap::new(),
        };
        for (index, entry) in entries.iter().enumerate() {
            let item = self.entry(index + 1, entry, &mut resolution.own)?;
            resolution.items.push(item);
        }
        Ok(resolution)
    }

    fn entry(
        &self,
        number: usize,
        entry: &AuthoredEntry,
        own: &mut BTreeMap<String, NewFragment>,
    ) -> Result<Item, AuthorError> {
        match entry {
            AuthoredEntry::Link(name) => Ok(Item::Link(name.clone())),
            AuthoredEntry::File(file) => self.file(&format!("entry {number}"), file, own),
        }
    }

    fn file(
        &self,
        label: &str,
        file: &AuthoredFile,
        own: &mut BTreeMap<String, NewFragment>,
    ) -> Result<Item, AuthorError> {
        self.check_target(label, &file.target)?;
        match &file.fragment {
            FragmentSource::Written(written) => {
                let fragment = self.place(label, written)?;
                let item = item(file, &fragment.path);
                keep_once(own, fragment)?;
                Ok(item)
            }
            FragmentSource::Kept(fragment) => self.kept(label, file, fragment),
        }
    }

    /// A target inside `.git` or outside the project is refused (REQ-004 §4, ADR-015).
    fn check_target(&self, label: &str, target: &str) -> Result<(), AuthorError> {
        check_storable(target)
            .map_err(|problem| self.refuse(label, unsafe_path("target", target, problem)))
    }

    /// Written content lands under the template's own folder (ADR-019 §1).
    fn place(&self, label: &str, written: &WrittenFragment) -> Result<NewFragment, AuthorError> {
        let refuse = |problem| self.refuse(label, unsafe_path("fragment", &written.path, problem));
        check_storable(&written.path).map_err(refuse)?;
        Ok(NewFragment {
            path: own_path(self.template, &written.path),
            bytes: written.bytes.clone(),
            executable: written.executable,
        })
    }

    fn kept(&self, label: &str, file: &AuthoredFile, fragment: &str) -> Result<Item, AuthorError> {
        if !fragment_paths(self.current).any(|used| used == fragment) {
            return Err(AuthorError::NotKept {
                entry: label.to_string(),
                fragment: fragment.to_string(),
            });
        }
        Ok(item(file, fragment))
    }

    fn refuse(&self, label: &str, problem: EntryProblem) -> AuthorError {
        AuthorError::Library(LibraryError::InvalidEntry {
            template: self.template.to_string(),
            entry: label.to_string(),
            problem,
        })
    }
}

/// Where a template keeps the fragments written for it (ADR-019 §1).
pub(super) fn own_path(template: &str, path: &str) -> String {
    format!("{template}/{path}")
}

/// The fragment paths a manifest's entries use, in order, links left out.
pub(super) fn fragment_paths(manifest: &Manifest) -> impl Iterator<Item = &str> {
    manifest.items.iter().filter_map(|item| match item {
        Item::Fragment(fragment) => Some(fragment.fragment.as_str()),
        Item::Link(_) => None,
    })
}

fn unsafe_path(field: &'static str, path: &str, problem: PathProblem) -> EntryProblem {
    EntryProblem::UnsafePath {
        field,
        path: path.to_string(),
        problem,
    }
}

fn item(file: &AuthoredFile, fragment: &str) -> Item {
    Item::Fragment(FragmentItem {
        fragment: fragment.to_string(),
        target: file.target.clone(),
        merge_type: file.merge_type.clone(),
        render: file.render,
    })
}

/// Two entries may share one written fragment, but only with the same content and mode.
fn keep_once(
    own: &mut BTreeMap<String, NewFragment>,
    fragment: NewFragment,
) -> Result<(), AuthorError> {
    match own.get(&fragment.path) {
        Some(held) if *held != fragment => Err(AuthorError::ConflictingFragment(fragment.path)),
        Some(_) => Ok(()),
        None => {
            own.insert(fragment.path.clone(), fragment);
            Ok(())
        }
    }
}
