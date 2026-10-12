//! The project folders ctxm created for its files, so that an unapply leaves the project as it
//! was before the first apply, folders included (DEF-002, REQ-001 §6).

use std::collections::BTreeSet;

use super::model::History;
use super::port::{ProjectError, ProjectFiles};

/// The folders on the way to `created` files that are not in the project now: those the write
/// will make. A folder the user has stays theirs and is never recorded.
pub fn missing_folders<'a>(
    project: &dyn ProjectFiles,
    created: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<String>, ProjectError> {
    let mut known = BTreeSet::new();
    let mut missing = BTreeSet::new();
    for path in created {
        for folder in ancestors(path) {
            if known.contains(folder) {
                continue;
            }
            if missing.contains(folder) || !project.is_folder(folder)? {
                // Every folder below a missing one is missing too.
                missing.extend(ancestors(path).filter(|other| other.len() >= folder.len()));
                break;
            }
            known.insert(folder);
        }
    }
    Ok(missing.into_iter().map(str::to_string).collect())
}

/// The folders of `path`, outermost first: `a`, `a/b` for `a/b/c.md`.
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at])
}

/// The recorded folders that hold no file of `after` (all of them when no history is left): an
/// unapply removes them when empty, and `after` no longer records them.
pub fn freed_folders(before: &History, after: Option<&mut History>) -> Vec<String> {
    let Some(after) = after else {
        return before.folders.clone();
    };
    let holds_managed = |folder: &str| {
        let inside = format!("{folder}/");
        after
            .files
            .iter()
            .any(|file| file.path.starts_with(&inside))
    };
    let (kept, freed): (Vec<String>, Vec<String>) = before
        .folders
        .iter()
        .cloned()
        .partition(|folder| holds_managed(folder));
    after.folders = kept;
    freed
}
