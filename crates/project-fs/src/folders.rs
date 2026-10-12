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

/// After a plan succeeded: the folders its removals emptied in `.ctxm/`, then the project
/// folders it names (`empty_folders`), each only when empty. Called after the backups are gone:
/// they sit beside their files, in these folders.
pub(crate) fn remove_unneeded_folders(root: &Path, removed: &[&str], empty_folders: &[String]) {
    for path in removed {
        remove_emptied(root, path);
    }
    for folder in empty_folders {
        remove_if_empty(root, folder);
    }
}

/// Removes a project folder the plan names, when it is empty (an unapply: a folder the apply
/// created, DEF-002). Every component must be a real folder, so a symlink on the way never leads
/// the removal outside the project. `remove_dir` refuses a folder with content, which stays; a
/// failure is no error, since every file is already written.
fn remove_if_empty(root: &Path, folder: &str) {
    let mut walked = root.to_path_buf();
    for segment in folder.split('/') {
        walked.push(segment);
        let is_real_folder = fs::symlink_metadata(&walked).is_ok_and(|found| found.is_dir());
        if !is_real_folder {
            return;
        }
    }
    let _ = fs::remove_dir(walked);
}

/// Removes the folders that removing `path` emptied, inside `.ctxm/` only, `.ctxm` itself
/// included: a plan that removes the lock and every copy leaves nothing of ctxm (REQ-001 §6).
/// `remove_dir` refuses a folder with content, which ends the climb; it stops before the
/// project root, whose relative path is empty.
fn remove_emptied(root: &Path, path: &str) {
    if !Path::new(path).starts_with(HISTORY_FOLDER) {
        return;
    }
    for folder in Path::new(path).ancestors().skip(1) {
        let is_root = folder.as_os_str().is_empty();
        if is_root || fs::remove_dir(root.join(folder)).is_err() {
            return;
        }
    }
}
