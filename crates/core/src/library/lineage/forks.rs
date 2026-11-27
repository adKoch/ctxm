//! The sources a template was forked from (`forked-from`): recorded, never followed.

use super::{Ancestor, AncestorKind};
use crate::library::paths::check_relative;
use crate::library::{LibraryStore, Manifest, StoreError};

/// Each `forked-from` entry in copy order, split at the last `@` (`joining.md`).
pub(super) fn forks(
    store: &dyn LibraryStore,
    manifest: &Manifest,
) -> Result<Vec<Ancestor>, StoreError> {
    let mut forks = Vec::new();
    for source in &manifest.forked_from {
        let (template, commit) = match source.rsplit_once('@') {
            Some((template, commit)) => (template, Some(commit.to_string())),
            None => (source.as_str(), None),
        };
        forks.push(Ancestor {
            template: template.to_string(),
            kind: AncestorKind::Forked { commit },
            in_library: holds(store, template)?,
        });
    }
    Ok(forks)
}

/// A name that is not canonical never reaches the store (`LibraryStore`).
fn holds(store: &dyn LibraryStore, template: &str) -> Result<bool, StoreError> {
    if check_relative(template).is_err() {
        return Ok(false);
    }
    Ok(store.read_template(template)?.is_some())
}
