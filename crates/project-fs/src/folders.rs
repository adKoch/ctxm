//! Folders a plan needs, and the ones a removal empties.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use ctxm_core::history::ProjectError;

use crate::error::failed;
use crate::undo::Undo;

const HISTORY_FOLDER: &str = ".ctxm";

/// Creates the folders on the way to `path` that are missing, noting each to be undone.
pub(crate) fn make_missing(
    root: &Path,
    path: &str,
    steps: &mut Vec<Undo>,
) -> Result<(), ProjectError> {
    let mut folder = root.to_path_buf();
    let mut segments = path.split('/').peekable();
    while let Some(segment) = segments.next() {
        if segments.peek().is_none() {
            break;
        }
        folder.push(segment);
        if is_missing(&folder) {
            fs::create_dir(&folder).map_err(|error| failed(path, &error))?;
            steps.push(Undo::RemoveFolder {
                folder: folder.clone(),
            });
        }
    }
    Ok(())
}

fn is_missing(folder: &Path) -> bool {
    matches!(fs::symlink_metadata(folder), Err(e) if e.kind() == ErrorKind::NotFound)
}

/// Removes the folders that removing `path` emptied, inside `.ctxm/` only and never `.ctxm`
/// itself. `remove_dir` refuses a folder with content, which ends the climb.
pub(crate) fn remove_emptied(root: &Path, path: &str) {
    let history = Path::new(HISTORY_FOLDER);
    if !Path::new(path).starts_with(history) {
        return;
    }
    for folder in Path::new(path).ancestors().skip(1) {
        let outside_history = folder == history || folder.as_os_str().is_empty();
        if outside_history || fs::remove_dir(root.join(folder)).is_err() {
            return;
        }
    }
}
