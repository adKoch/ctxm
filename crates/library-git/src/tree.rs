//! Looking up and listing things in a committed git tree. Symlinks are never followed.

use std::path::Path;

use ctxm_core::library::{check_relative, StoreError};
use git2::{ErrorCode, ObjectType, Oid, Repository, Tree, TreeEntry};

/// The git file mode of a symlink.
const SYMLINK_MODE: i32 = 0o120000;
const TEMPLATE_FILE: &str = "template.toml";

/// What a path names in a tree, known from the tree entry alone: no object is loaded.
pub(crate) enum Node {
    File(Oid),
    Directory(Oid),
}

/// The node at `path` below `root`, or `None` when there is none. A symlink at the path is an
/// error; a symlink on the way leads nowhere, because only trees are descended into.
pub(crate) fn find(root: &Tree<'_>, path: &str) -> Result<Option<Node>, StoreError> {
    match root.get_path(Path::new(path)) {
        Ok(entry) => node_of(&entry, path),
        Err(error) if error.code() == ErrorCode::NotFound => Ok(None),
        Err(error) => Err(failure(path, error)),
    }
}

fn node_of(entry: &TreeEntry<'_>, path: &str) -> Result<Option<Node>, StoreError> {
    if entry.filemode_raw() == SYMLINK_MODE {
        return Err(StoreError(format!(
            "{path:?} is a symlink; the library does not follow symlinks"
        )));
    }
    Ok(match entry.kind() {
        Some(ObjectType::Blob) => Some(Node::File(entry.id())),
        Some(ObjectType::Tree) => Some(Node::Directory(entry.id())),
        _ => None,
    })
}

/// The names of the directories below `templates` that hold a regular `template.toml`, nested
/// ones joined with `/`, in no particular order. A name that is not a canonical relative path
/// (control characters, a trailing dot, not UTF-8) cannot be flattened, so it is not listed.
pub(crate) fn template_names(
    repository: &Repository,
    templates: &Tree<'_>,
) -> Result<Vec<String>, StoreError> {
    let mut walk = TemplateWalk {
        repository,
        names: Vec::new(),
    };
    walk.collect(templates, "")?;
    Ok(walk.names)
}

struct TemplateWalk<'repo> {
    repository: &'repo Repository,
    names: Vec<String>,
}

impl TemplateWalk<'_> {
    fn collect(&mut self, folder: &Tree<'_>, prefix: &str) -> Result<(), StoreError> {
        for entry in folder
            .iter()
            .filter(|entry| entry.kind() == Some(ObjectType::Tree))
        {
            let Some(name) = entry.name().map(|name| format!("{prefix}{name}")) else {
                continue;
            };
            let child = self
                .repository
                .find_tree(entry.id())
                .map_err(|error| failure(&name, error))?;
            self.add_if_template(&child, &name);
            self.collect(&child, &format!("{name}/"))?;
        }
        Ok(())
    }

    fn add_if_template(&mut self, folder: &Tree<'_>, name: &str) {
        if holds_template_file(folder) && check_relative(name).is_ok() {
            self.names.push(name.to_string());
        }
    }
}

fn holds_template_file(folder: &Tree<'_>) -> bool {
    folder.get_name(TEMPLATE_FILE).is_some_and(|entry| {
        entry.kind() == Some(ObjectType::Blob) && entry.filemode_raw() != SYMLINK_MODE
    })
}

/// A git failure while reading `path`, in the port's error type.
pub(crate) fn failure(path: &str, error: git2::Error) -> StoreError {
    StoreError(format!("{path:?}: {}", error.message()))
}
