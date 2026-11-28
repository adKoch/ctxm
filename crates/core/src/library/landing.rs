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
    let path = &fragment.fragment;
    if let Some(bytes) = store.read_fragment(path)? {
        let target = fragment.target.clone();
        let file = path.clone();
        return Ok(vec![Landing {
            target,
            file,
            bytes,
        }]);
    }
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
