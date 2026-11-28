//! What one reading of a store's releases found, for every template at once: what a caller that
//! asks about many templates reads instead of one listing per template (`listed_once.rs`).

use std::collections::BTreeMap;

use super::Release;
use crate::library::store::StoreError;

/// The releases of every template of a library, as one reading of the store found them. Each
/// template has what `ReleaseStore::list_releases` answers for it: its releases in any order,
/// or the error of the first of its releases that cannot be read. One template's error is no
/// other template's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllReleases {
    by_template: BTreeMap<String, Result<Vec<Release>, StoreError>>,
}

impl AllReleases {
    /// Keeps what reading one release of `template` gave. A template keeps its first error
    /// alone, as `list_releases` answers the first: a version exists and cannot be read.
    pub fn add(&mut self, template: &str, read: Result<Release, StoreError>) {
        let held = self.by_template.entry(template.to_string());
        let held = held.or_insert_with(|| Ok(Vec::new()));
        match (held, read) {
            (Ok(releases), Ok(release)) => releases.push(release),
            (held @ Ok(_), Err(error)) => *held = Err(error),
            (Err(_), _) => {}
        }
    }

    /// What `list_releases(template)` answers: empty for a template with no release.
    pub fn of(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let held = self.by_template.get(template).cloned();
        held.unwrap_or_else(|| Ok(Vec::new()))
    }
}
