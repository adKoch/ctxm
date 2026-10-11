//! Paths that name one file or need one name to be a file and a folder. Case is ignored because
//! macOS and Windows file systems fold it: `CLAUDE.md` and `claude.md` are one file there.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Collision {
    /// The path names the same file as an earlier one.
    SameFile(String),
    /// The path is a file here and the folder of another path.
    FileIsFolder(String),
}

/// The first collision among `paths`, if any.
pub(super) fn find_collision<'a>(paths: impl Iterator<Item = &'a str>) -> Option<Collision> {
    let keys: Vec<(String, &str)> = paths.map(|path| (path.to_lowercase(), path)).collect();
    same_file(&keys).or_else(|| file_is_folder(&keys))
}

fn same_file(keys: &[(String, &str)]) -> Option<Collision> {
    let mut seen = BTreeSet::new();
    let repeated = keys.iter().find(|(key, _)| !seen.insert(key.as_str()));
    repeated.map(|(_, path)| Collision::SameFile((*path).to_string()))
}

fn file_is_folder(keys: &[(String, &str)]) -> Option<Collision> {
    let sorted: BTreeSet<&str> = keys.iter().map(|(key, _)| key.as_str()).collect();
    keys.iter()
        .find(|(key, _)| has_path_below(&sorted, key))
        .map(|(_, path)| Collision::FileIsFolder((*path).to_string()))
}

/// Whether some key starts with `key/`: in sorted order such a key follows `key/` directly, so
/// one lookup per key keeps the check O(n log n) on a hostile lock with many entries.
fn has_path_below(sorted: &BTreeSet<&str>, key: &str) -> bool {
    let folder = format!("{key}/");
    let first_from_folder = sorted.range(folder.as_str()..).next();
    first_from_folder.is_some_and(|next| next.starts_with(&folder))
}
