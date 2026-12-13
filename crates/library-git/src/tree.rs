//! Looking up and listing things in a committed git tree. Symlinks are never followed.

use std::path::Path;

use ctxm_core::library::{check_preset_name, check_relative, escaped, StoreError};
use git2::{ErrorCode, ObjectType, Oid, Repository, Tree, TreeEntry};

use crate::error::quoted;
use crate::placement::EXECUTABLE_FILE;

/// The git file mode of a symlink.
const SYMLINK_MODE: i32 = 0o120000;
const TEMPLATE_FILE: &str = "template.toml";

/// What a path names in a tree, known from the tree entry alone: no object is loaded.
pub(crate) enum Node {
    File { id: Oid, executable: bool },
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
            "{} is a symlink; the library does not follow symlinks",
            quoted(path)
        )));
    }
    Ok(match entry.kind() {
        Some(ObjectType::Blob) => Some(Node::File {
            id: entry.id(),
            executable: entry.filemode_raw() == EXECUTABLE_FILE as i32,
        }),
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

/// The names (without `.toml`) of regular, non-symlink `.toml` files directly inside
/// `local/presets/` whose stem matches `check_preset_name`.
pub(crate) fn preset_names(presets: &Tree<'_>) -> Vec<String> {
    presets
        .iter()
        .filter(|entry| {
            entry.kind() == Some(ObjectType::Blob) && entry.filemode_raw() != SYMLINK_MODE
        })
        .filter_map(|entry| {
            let stem = entry.name()?.strip_suffix(".toml")?;
            check_preset_name(stem).ok().map(|()| stem.to_string())
        })
        .collect()
}

/// Appends the path (`prefix` plus the names on the way) of every regular file below `folder`.
/// A symlink, a submodule or a name that is not a canonical path is an error: a copy of the
/// directory could not be faithful, so it is refused rather than made partly.
// One `match` over the kinds of entry reads better unsplit (clean-code, Exceptions): 25 lines.
pub(crate) fn collect_files(
    repository: &Repository,
    folder: &Tree<'_>,
    prefix: &str,
    files: &mut Vec<String>,
) -> Result<(), StoreError> {
    for entry in folder.iter() {
        let path = member_path(&entry, prefix)?;
        match entry.kind() {
            Some(ObjectType::Blob) if entry.filemode_raw() != SYMLINK_MODE => files.push(path),
            Some(ObjectType::Tree) => {
                let child = repository
                    .find_tree(entry.id())
                    .map_err(|error| failure(&path, error))?;
                collect_files(repository, &child, &format!("{path}/"), files)?;
            }
            _ => {
                return Err(StoreError(format!(
                    "{} is not a regular file or folder",
                    quoted(&path)
                )))
            }
        }
    }
    Ok(())
}

fn member_path(entry: &TreeEntry<'_>, prefix: &str) -> Result<String, StoreError> {
    let path = entry.name().map(|name| format!("{prefix}{name}"));
    path.filter(|path| check_relative(path).is_ok())
        .ok_or_else(|| {
            StoreError(format!(
                "{} holds a name that is not a canonical path",
                quoted(prefix)
            ))
        })
}

/// A git failure while reading `path`, in the port's error type. A read that has no path names
/// what it read instead (`"the pinned commit"`), quoted the same way. Git's message may quote a
/// path of the library, so it is escaped too.
pub(crate) fn failure(path: &str, error: git2::Error) -> StoreError {
    StoreError(format!("{}: {}", quoted(path), escaped(error.message())))
}
