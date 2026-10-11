//! `ctxm library init`: a git repository with the `local/` layout and one commit, made with
//! `git2` (no `git` binary, ADR-009). The layout is the one the git adapter reads
//! (`ctxm-library-git`).

use std::fs;
use std::path::Path;

use git2::{Repository, Signature};

use crate::error::CliError;

/// Git keeps no empty folders, so each layout folder holds this placeholder file.
const PLACEHOLDER: &str = ".gitkeep";
const LAYOUT: [&str; 2] = ["local/templates", "local/fragments"];
const FIRST_COMMIT: &str = "Create the ctxm library";

/// Creates the library at `path`, which must not exist or be an empty folder; otherwise it
/// refuses and changes nothing.
pub fn initialise(path: &Path) -> Result<(), CliError> {
    refuse_unless_free(path)?;
    let repository = Repository::init(path).map_err(|error| failure(path, error))?;
    write_layout(path)?;
    commit_layout(&repository).map_err(|error| failure(path, error))
}

fn refuse_unless_free(path: &Path) -> Result<(), CliError> {
    match fs::read_dir(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(CliError::library_exists(path)),
        Ok(entries) => refuse_unless_empty(entries, path),
    }
}

fn refuse_unless_empty(mut entries: fs::ReadDir, path: &Path) -> Result<(), CliError> {
    if entries.next().is_none() {
        return Ok(());
    }
    Err(CliError::library_exists(path))
}

fn write_layout(root: &Path) -> Result<(), CliError> {
    for folder in LAYOUT {
        let directory = root.join(folder);
        fs::create_dir_all(&directory)
            .map_err(|error| CliError::io("create", &directory, &error))?;
        let placeholder = directory.join(PLACEHOLDER);
        fs::write(&placeholder, "").map_err(|error| CliError::io("write", &placeholder, &error))?;
    }
    Ok(())
}

fn commit_layout(repository: &Repository) -> Result<(), git2::Error> {
    let mut index = repository.index()?;
    for folder in LAYOUT {
        index.add_path(&Path::new(folder).join(PLACEHOLDER))?;
    }
    index.write()?;
    let tree = repository.find_tree(index.write_tree()?)?;
    let author = author(repository)?;
    repository.commit(Some("HEAD"), &author, &author, FIRST_COMMIT, &tree, &[])?;
    Ok(())
}

/// The user's git identity when configured, otherwise a fixed one: `init` must work on a
/// machine that never set up git.
fn author(repository: &Repository) -> Result<Signature<'static>, git2::Error> {
    match repository.signature() {
        Ok(signature) => Ok(signature.to_owned()),
        Err(_) => Signature::now("ctxm", "ctxm@localhost"),
    }
}

fn failure(path: &Path, error: git2::Error) -> CliError {
    CliError::io("create the library at", path, &error.message())
}

#[cfg(test)]
mod tests;
