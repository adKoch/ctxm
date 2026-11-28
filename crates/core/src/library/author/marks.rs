//! Code marks of the planned entries (ADR-008 §2, ADR-019 §4): why a file an entry puts into a
//! project can run code, from the same `risks_of` an apply uses.

use super::overlay::PlannedStore;
use super::PlannedEntry;
use crate::apply::{risks_of, CodeRisk};
use crate::library::landing::{landings, Landing};
use crate::library::{FragmentItem, Item, LibraryStore, StoreError};

/// Marks entries over the library as it will be after the save, so written content and files
/// written below a kept directory fragment are marked where they land.
pub(super) struct Marking<'a> {
    pub store: &'a PlannedStore<'a>,
}

impl Marking<'_> {
    pub fn planned(&self, items: &[Item]) -> Result<Vec<PlannedEntry>, StoreError> {
        items.iter().map(|item| self.entry(item)).collect()
    }

    fn entry(&self, item: &Item) -> Result<PlannedEntry, StoreError> {
        let risks = match item {
            Item::Link(_) => Vec::new(),
            Item::Fragment(fragment) => self.risks(fragment)?,
        };
        Ok(PlannedEntry {
            item: item.clone(),
            risks,
        })
    }

    /// A directory fragment lands as one file per file below it, each marked on its own path.
    fn risks(&self, fragment: &FragmentItem) -> Result<Vec<CodeRisk>, StoreError> {
        let mut risks = Vec::new();
        for landing in landings(self.store, fragment)? {
            for risk in self.file_risks(&landing)? {
                if !risks.contains(&risk) {
                    risks.push(risk);
                }
            }
        }
        Ok(risks)
    }

    fn file_risks(&self, landing: &Landing) -> Result<Vec<CodeRisk>, StoreError> {
        let bytes = self.store.read_fragment(&landing.file)?.unwrap_or_default();
        let executable = self.store.is_executable(&landing.file)?;
        Ok(risks_of(&landing.target, &bytes, executable))
    }
}
