//! Looking up and listing things in a committed git tree. Symlinks are never followed.

use std::path::Path;

use ctxm_core::library::StoreError;
use git2::{Blob, ErrorCode, ObjectType, Repository, Tree, TreeEntry};

/// The git file mode of a symlink.
const SYMLINK_MODE: i32 = 0o120000;
const TEMPLATE_FILE: &str = "template.toml";

/// What a path names in a tree.
pub(crate) enum Node<'repo> {
    File(Blob<'repo>),
    Directory(Tree<'repo>),
}

/// The node at `path` below `root`, or `None` when there is none. A symlink at the path is an
/// error; a symlink on the way leads nowhere, because only trees are descended into.
pub(crate) fn find<'repo>(
    repository: &'repo Repository,
    root: &Tree<'repo>,
    path: &str,
) -> Result<Option<Node<'repo>>, StoreError> {
    match root.get_path(Path::new(path)) {
        Ok(entry) => node_of(repository, &entry, path),
        Err(error) if error.code() == ErrorCode::NotFound => Ok(None),
        Err(error) => Err(failure(path, error)),
    }
}

fn node_of<'repo>(
    repository: &'repo Repository,
    entry: &TreeEntry<'_>,
    path: &str,
) -> Result<Option<Node<'repo>>, StoreError> {
    if entry.filemode_raw() == SYMLINK_MODE {
        return Err(StoreError(format!(
            "{path} is a symlink; the library does not follow symlinks"
        )));
    }
    let node = match entry.kind() {
        Some(ObjectType::Blob) => repository.find_blob(entry.id()).map(Node::File),
        Some(ObjectType::Tree) => repository.find_tree(entry.id()).map(Node::Directory),
        _ => return Ok(None),
    };
    node.map(Some).map_err(|error| failure(path, error))
}

/// The names of the directories below `templates` that hold a regular `template.toml`, nested
/// ones joined with `/`, in no particular order.
pub(crate) fn template_names(
    repository: &Repository,
    templates: &Tree<'_>,
) -> Result<Vec<String>, StoreError> {
    let mut names = Vec::new();
    collect_templates(repository, templates, "", &mut names)?;
    Ok(names)
}

fn collect_templates(
    repository: &Repository,
    folder: &Tree<'_>,
    prefix: &str,
    names: &mut Vec<String>,
) -> Result<(), StoreError> {
    for entry in folder
        .iter()
        .filter(|entry| entry.kind() == Some(ObjectType::Tree))
    {
        // A name that is not UTF-8 cannot be a canonical template name.
        let Some(name) = entry.name().map(|name| format!("{prefix}{name}")) else {
            continue;
        };
        let child = repository
            .find_tree(entry.id())
            .map_err(|error| failure(&name, error))?;
        if holds_template_file(&child) {
            names.push(name.clone());
        }
        collect_templates(repository, &child, &format!("{name}/"), names)?;
    }
    Ok(())
}

fn holds_template_file(folder: &Tree<'_>) -> bool {
    folder.get_name(TEMPLATE_FILE).is_some_and(|entry| {
        entry.kind() == Some(ObjectType::Blob) && entry.filemode_raw() != SYMLINK_MODE
    })
}

/// A git failure while reading `path`, in the port's error type.
pub(crate) fn failure(path: &str, error: git2::Error) -> StoreError {
    StoreError(format!("{path}: {}", error.message()))
}
