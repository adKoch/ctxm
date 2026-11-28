//! Where the files of a fragment land in a project: a file fragment at its target, a
//! directory fragment as one file per file below it, in whatever store it is asked of.

use super::{FragmentItem, LibraryStore, StoreError};

/// One fragment file and the project path an apply writes it to.
pub(super) struct Landing {
    pub target: String,
    pub file: String,
}

pub(super) fn landings(
    store: &dyn LibraryStore,
    fragment: &FragmentItem,
) -> Result<Vec<Landing>, StoreError> {
    let path = &fragment.fragment;
    if store.read_fragment(path)?.is_some() {
        return Ok(vec![Landing {
            target: fragment.target.clone(),
            file: path.clone(),
        }]);
    }
    let below = |file: String| Landing {
        target: format!("{}{}", fragment.target, &file[path.len()..]),
        file,
    };
    Ok(store
        .list_fragment_files(path)?
        .into_iter()
        .map(below)
        .collect())
}
