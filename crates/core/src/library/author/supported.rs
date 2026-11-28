//! Each entry's merge type must be one its target's format handler offers (ADR-011), checked by
//! the handler an apply uses, so a template is refused when saved rather than at every apply.

use super::overlay::PlannedStore;
use super::AuthorError;
use crate::apply::format::handler_for;
use crate::handler::HandlerError;
use crate::library::landing::landings;
use crate::library::{EntryProblem, FragmentItem, Item, LibraryError, LibraryStore};
use crate::merge_type::MergeType;

/// Checks the entries of template `template` over the library as it will be after the save.
pub(super) struct MergeTypeCheck<'a> {
    store: &'a PlannedStore<'a>,
    template: &'a str,
}

impl<'a> MergeTypeCheck<'a> {
    pub fn over(store: &'a PlannedStore<'a>, template: &'a str) -> Self {
        Self { store, template }
    }

    pub fn check(&self, items: &[Item]) -> Result<(), AuthorError> {
        for (index, item) in items.iter().enumerate() {
            if let Item::Fragment(fragment) = item {
                self.check_entry(index + 1, fragment)?;
            }
        }
        Ok(())
    }

    /// A directory fragment's files are checked one by one, as each lands on its own target. A
    /// name flattening could not parse was refused before this check.
    fn check_entry(&self, number: usize, fragment: &FragmentItem) -> Result<(), AuthorError> {
        let Some(Ok(merge_type)) = fragment.merge_type.as_deref().map(str::parse::<MergeType>)
        else {
            return Ok(());
        };
        for landing in landings(self.store, fragment)? {
            let bytes = self.store.read_fragment(&landing.file)?.unwrap_or_default();
            let handler = handler_for(&landing.target, &[], &bytes);
            handler
                .check_merge_type(&landing.target, &bytes, merge_type)
                .map_err(|error| self.refuse(number, error))?;
        }
        Ok(())
    }

    fn refuse(&self, number: usize, error: HandlerError) -> AuthorError {
        let HandlerError::UnsupportedMergeType {
            target,
            handler,
            merge_type,
        } = error;
        AuthorError::Library(LibraryError::InvalidEntry {
            template: self.template.to_string(),
            entry: format!("entry {number}"),
            problem: EntryProblem::UnsupportedMergeType {
                target,
                handler,
                merge_type,
            },
        })
    }
}
