//! The template's file as the branch's tip holds it, and the check that the user's working tree
//! still shows exactly that file.

use std::fs;
use std::path::Path;

use ctxm_core::library::{check_relative, LibraryError, WriteError};
use git2::{Commit, ErrorCode, FileMode, Index, Oid, Repository, Tree};

use super::failed;
use crate::library::TEMPLATES;
use crate::placement::Placement;

/// A file of the tip's tree, with its text.
pub(super) struct CommittedFile {
    pub path: String,
    pub id: Oid,
    pub executable: bool,
    pub text: String,
}

/// The template's `template.toml` in `parent`; a name that is no local template is refused.
pub(super) fn committed_template(
    repository: &Repository,
    parent: &Commit<'_>,
    template: &str,
) -> Result<CommittedFile, WriteError> {
    let unknown = || WriteError::UnknownTemplate(template.to_string());
    check_relative(template).map_err(|_| unknown())?;
    let path = format!("{TEMPLATES}/{template}/template.toml");
    let tree = parent.tree().map_err(failed)?;
    let Some((id, executable)) = regular_file(&tree, &path)? else {
        return Err(unknown());
    };
    let blob = repository.find_blob(id).map_err(failed)?;
    let text = String::from_utf8(blob.content().to_vec()).map_err(|_| not_utf8(template))?;
    Ok(CommittedFile {
        path,
        id,
        executable,
        text,
    })
}

/// The blob id and executable bit of the regular file at `path`; `None` when there is none, or
/// when it is a symlink, which the listing does not show either: such a template is unknown.
fn regular_file(tree: &Tree<'_>, path: &str) -> Result<Option<(Oid, bool)>, WriteError> {
    let entry = match tree.get_path(Path::new(path)) {
        Ok(entry) => entry,
        Err(error) if error.code() == ErrorCode::NotFound => return Ok(None),
        Err(error) => return Err(failed(error)),
    };
    let mode = entry.filemode();
    let executable = mode == i32::from(FileMode::BlobExecutable);
    let regular = executable || mode == i32::from(FileMode::Blob);
    Ok(regular.then(|| (entry.id(), executable)))
}

fn not_utf8(template: &str) -> WriteError {
    WriteError::Template(LibraryError::Unreadable {
        template: template.to_string(),
        message: "template.toml is not valid UTF-8".to_string(),
    })
}

/// Whether the user's index entry (blob and mode) and working-tree bytes at `committed.path` are
/// the committed version: anything else is unsaved work a save must not overwrite. The execute
/// bit on disk is not compared.
pub(super) fn holds_committed(root: &Path, index: &Index, committed: &Placement<'_>) -> bool {
    let wanted = committed.index_entry();
    let staged = index.get_path(Path::new(&committed.path), 0);
    let staged_as_committed =
        staged.is_some_and(|entry| entry.id == wanted.id && entry.mode == wanted.mode);
    let on_disk = read_without_symlinks(root, &committed.path);
    staged_as_committed && on_disk.as_deref() == Some(committed.bytes)
}

/// The bytes of the regular file at `path` below `root`, reached through real folders only;
/// `None` for anything else, so nothing is ever written through a symlink.
pub(super) fn read_without_symlinks(root: &Path, path: &str) -> Option<Vec<u8>> {
    let mut walked = root.to_path_buf();
    for segment in path.split('/') {
        walked.push(segment);
        let found = fs::symlink_metadata(&walked).ok()?;
        if found.file_type().is_symlink() {
            return None;
        }
    }
    let found = fs::symlink_metadata(&walked).ok()?;
    found.is_file().then(|| fs::read(&walked).ok()).flatten()
}
