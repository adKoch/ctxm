//! Where the files of a fragment land in a project: a file fragment at its target, a
//! directory fragment as one file per file below it, in whatever store it is asked of. Each
//! landing carries the file's content, so a caller reads it once.

use super::{FragmentItem, LibraryStore, StoreError};

/// One fragment file, its content, and the project path an apply writes it to.
pub(super) struct Landing {
    pub target: String,
    pub file: String,
    pub bytes: Vec<u8>,
}

/// The files of `fragment` in `store`, each where it lands; none when the store holds no
/// fragment at its path.
pub(super) fn landings(
    store: &dyn LibraryStore,
    fragment: &FragmentItem,
) -> Result<Vec<Landing>, StoreError> {
    let Some(bytes) = store.read_fragment(&fragment.fragment)? else {
        return landings_below(store, fragment);
    };
    Ok(vec![Landing {
        target: fragment.target.clone(),
        file: fragment.fragment.clone(),
        bytes,
    }])
}

/// The files below a directory fragment, each at its target's path below the fragment's target.
/// A listed file the store cannot read (it vanished since the listing) is skipped.
fn landings_below(
    store: &dyn LibraryStore,
    fragment: &FragmentItem,
) -> Result<Vec<Landing>, StoreError> {
    let path = &fragment.fragment;
    let mut landed = Vec::new();
    for file in store.list_fragment_files(path)? {
        if let Some(bytes) = store.read_fragment(&file)? {
            let below = file.strip_prefix(path.as_str()).unwrap_or_default();
            let target = format!("{}{below}", fragment.target);
            landed.push(Landing {
                target,
                file,
                bytes,
            });
        }
    }
    Ok(landed)
}
