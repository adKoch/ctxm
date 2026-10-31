//! The template's file as the branch's tip holds it, and the check that the user's working tree
//! still shows exactly that file.

use std::fs;
use std::path::Path;

use ctxm_core::library::{check_relative, LibraryError, WriteError};
use git2::{Commit, Oid, Repository};

use super::failed;
use crate::library::TEMPLATES;
use crate::tree::{find, Node};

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
    let found = find(&tree, &path).map_err(|error| WriteError::Failed(error.0))?;
    let Some(Node::File { id, executable }) = found else {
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

fn not_utf8(template: &str) -> WriteError {
    WriteError::Template(LibraryError::Unreadable {
        template: template.to_string(),
        message: "template.toml is not valid UTF-8".to_string(),
    })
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
