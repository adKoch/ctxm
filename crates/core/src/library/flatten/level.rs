//! What one template contributes while its items are walked, before overrides are settled.

use std::collections::{BTreeMap, HashSet};

use super::Part;
use crate::library::entry::EntryChecker;
use crate::library::error::LibraryError;
use crate::library::flattened::Candidate;
use crate::library::manifest::FragmentItem;

/// One template's entries and variables so far; `checker` knows where the template is read.
pub(super) struct Level<'a> {
    pub checker: EntryChecker<'a>,
    pub candidates: Vec<Candidate>,
    pub variables: BTreeMap<String, String>,
    own_keys: HashSet<(String, String)>,
}

impl<'a> Level<'a> {
    pub fn new(checker: EntryChecker<'a>) -> Self {
        Self {
            checker,
            candidates: Vec::new(),
            variables: BTreeMap::new(),
            own_keys: HashSet::new(),
        }
    }

    pub fn add_linked(&mut self, linked: Part) {
        let entries = linked.entries.into_iter();
        self.candidates.extend(entries.map(Candidate::linked));
        self.variables.extend(linked.variables);
    }

    pub fn add_own(&mut self, label: &str, fragment: &FragmentItem) -> Result<(), LibraryError> {
        let entry = self.checker.fragment(label, fragment)?;
        let key = (entry.fragment.clone(), entry.target.clone());
        if !self.own_keys.insert(key) {
            return Err(self.checker.duplicate(label));
        }
        self.candidates.push(Candidate::own(entry));
        Ok(())
    }
}
