//! Creating a new library: a repository with the `local/` layout and one commit (ADR-014).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use ctxm_core::library::escaped;
use git2::Repository;

use crate::error::{quoted_path, OpenError};
use crate::identity::committer;
use crate::library::{GitLibrary, FRAGMENTS, TEMPLATES};

/// Git keeps no empty folders, so each layout folder holds this placeholder file.
const PLACEHOLDER: &str = ".gitkeep";
const FIRST_COMMIT: &str = "Create the ctxm library";

/// Why a library could not be created. Paths print `quoted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateError {
    /// The location holds something already (or is a file); nothing was changed.
    Occupied { path: PathBuf },
    /// A file system or git failure; whatever this call created was removed again. `reason` is
    /// escaped already and printed as it is.
    Failed { path: PathBuf, reason: String },
}

impl fmt::Display for CreateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Occupied { path } => {
                write!(
                    formatter,
                    "there is already something at {}",
                    quoted_path(path)
                )
            }
            Self::Failed { path, reason } => write!(
                formatter,
                "cannot create the library at {}: {reason}",
                quoted_path(path)
            ),
        }
    }
}

impl std::error::Error for CreateError {}

impl GitLibrary {
    /// Creates the library at `path`, which must not exist or be an empty folder, and opens it
    /// at its one commit. On failure it removes what this call created and nothing else.
    pub fn create(path: &Path) -> Result<Self, CreateError> {
        ensure_free(path)?;
        let created = Created::before(path);
        build(path)
            .and_then(|()| GitLibrary::open(path).map_err(|error| not_opened(path, &error)))
            .inspect_err(|_| created.undo(path))
    }
}

fn ensure_free(path: &Path) -> Result<(), CreateError> {
    match fs::read_dir(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => ensure_not_dangling(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => occupied_by_file(path),
        Err(error) => Err(failed(path, error)),
        Ok(entries) => ensure_empty(entries, path),
    }
}

/// `read_dir` says "not found" for a dangling symlink too, which is not ours to replace.
fn ensure_not_dangling(path: &Path) -> Result<(), CreateError> {
    if fs::symlink_metadata(path).is_ok() {
        return occupied(path);
    }
    Ok(())
}

/// The location or one of its parents is a file: name the one that is in the way.
fn occupied_by_file(path: &Path) -> Result<(), CreateError> {
    let blocking = path
        .ancestors()
        .find(|ancestor| fs::symlink_metadata(ancestor).is_ok_and(|found| !found.is_dir()))
        .unwrap_or(path);
    occupied(blocking)
}

fn ensure_empty(mut entries: fs::ReadDir, path: &Path) -> Result<(), CreateError> {
    if entries.next().is_none() {
        return Ok(());
    }
    occupied(path)
}

fn occupied(path: &Path) -> Result<(), CreateError> {
    Err(CreateError::Occupied {
        path: path.to_path_buf(),
    })
}

/// A git or operating-system reason may quote the location, so it is escaped here, where the
/// message is made (ADR-014 §4).
fn failed(path: &Path, reason: impl fmt::Display) -> CreateError {
    CreateError::Failed {
        path: path.to_path_buf(),
        reason: escaped(&reason.to_string()),
    }
}

/// An `OpenError` escaped its names where its message was made; escaping it again would double
/// every backslash.
pub(crate) fn not_opened(path: &Path, error: &OpenError) -> CreateError {
    CreateError::Failed {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

/// Whether anything is there, a dangling symlink included: it must never count as ours.
fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// What a failed call must remove again.
enum Created {
    /// The location was an empty folder: only what was put into it.
    Contents,
    /// The location did not exist: this folder, the first `create_dir_all` makes, and all below.
    Folder(PathBuf),
}

impl Created {
    fn before(path: &Path) -> Self {
        if exists(path) {
            return Self::Contents;
        }
        let mut missing = path;
        while let Some(parent) = missing.parent().filter(|parent| !exists(parent)) {
            missing = parent;
        }
        Self::Folder(missing.to_path_buf())
    }

    /// Best effort: the error being reported is the original one.
    fn undo(&self, path: &Path) {
        let _ = match self {
            Self::Contents => remove_contents(path),
            Self::Folder(folder) => fs::remove_dir_all(folder),
        };
    }
}

fn remove_contents(path: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?.path();
        if entry.is_dir() {
            fs::remove_dir_all(entry)?;
        } else {
            fs::remove_file(entry)?;
        }
    }
    Ok(())
}

fn build(path: &Path) -> Result<(), CreateError> {
    fs::create_dir_all(path).map_err(|error| failed(path, error))?;
    let repository = Repository::init(path).map_err(|error| failed(path, error))?;
    write_layout(path).map_err(|error| failed(path, error))?;
    commit_layout(&repository).map_err(|error| failed(path, error.message()))
}

fn write_layout(root: &Path) -> std::io::Result<()> {
    for folder in [TEMPLATES, FRAGMENTS] {
        let directory = root.join(folder);
        fs::create_dir_all(&directory)?;
        fs::write(directory.join(PLACEHOLDER), "")?;
    }
    Ok(())
}

fn commit_layout(repository: &Repository) -> Result<(), git2::Error> {
    let mut index = repository.index()?;
    for folder in [TEMPLATES, FRAGMENTS] {
        index.add_path(&Path::new(folder).join(PLACEHOLDER))?;
    }
    index.write()?;
    let tree = repository.find_tree(index.write_tree()?)?;
    let author = committer(repository)?;
    repository.commit(Some("HEAD"), &author, &author, FIRST_COMMIT, &tree, &[])?;
    Ok(())
}

#[cfg(test)]
mod tests;
