//! Checks one entry of a template against the library before anything is written (ADR-008, ADR-011).

use super::error::{EntryProblem, LibraryError};
use super::flattened::FlatEntry;
use super::manifest::FragmentItem;
use super::paths::check_relative;
use super::store::LibraryStore;

/// Checks the entries of one template; `template` names it in every error.
pub(crate) struct EntryChecker<'a> {
    pub store: &'a dyn LibraryStore,
    pub template: &'a str,
}

impl EntryChecker<'_> {
    pub fn fragment(&self, entry: &str, item: &FragmentItem) -> Result<FlatEntry, LibraryError> {
        self.check_path(entry, "target", &item.target)?;
        self.check_path(entry, "fragment", &item.fragment)?;
        self.check_fragment_exists(entry, &item.fragment)?;
        Ok(FlatEntry {
            fragment: item.fragment.clone(),
            target: item.target.clone(),
            merge_type: self.parse_merge_type(entry, item)?,
            render: item.render,
            source: self.template.to_string(),
        })
    }

    pub fn link(&self, entry: &str, name: &str) -> Result<(), LibraryError> {
        self.check_path(entry, "link", name)
    }

    pub fn duplicate(&self, entry: &str) -> LibraryError {
        self.refuse(entry, EntryProblem::Duplicate)
    }

    fn check_path(&self, entry: &str, field: &'static str, path: &str) -> Result<(), LibraryError> {
        check_relative(path).map_err(|problem| {
            let path = path.to_string();
            self.refuse(
                entry,
                EntryProblem::UnsafePath {
                    field,
                    path,
                    problem,
                },
            )
        })
    }

    fn check_fragment_exists(&self, entry: &str, path: &str) -> Result<(), LibraryError> {
        if self.store.fragment_exists(path)? {
            return Ok(());
        }
        Err(self.refuse(entry, EntryProblem::MissingFragment(path.to_string())))
    }

    fn parse_merge_type(
        &self,
        entry: &str,
        item: &FragmentItem,
    ) -> Result<Option<crate::MergeType>, LibraryError> {
        let Some(name) = &item.merge_type else {
            return Ok(None);
        };
        match name.parse() {
            Ok(merge_type) => Ok(Some(merge_type)),
            Err(_) => Err(self.refuse(entry, EntryProblem::UnknownMergeType(name.clone()))),
        }
    }

    fn refuse(&self, entry: &str, problem: EntryProblem) -> LibraryError {
        LibraryError::InvalidEntry {
            template: self.template.to_string(),
            entry: entry.to_string(),
            problem,
        }
    }
}
