//! The files of the folder `template add <name> <folder>` reads, at any depth, each as a fragment
//! at its path in the folder (`/`-separated), sorted by that path. A symbolic link inside is
//! refused, never followed, as ctxm never follows one; so is anything that is not a file or a
//! folder. The named folder is the one exception: the user named it.

use std::fs::{self, Metadata};
use std::path::Path;

use ctxm_core::library::WrittenFragment;

use super::file::is_executable;
use crate::error::{shown, CliError};

/// Whether the named path is a folder (or a link the user named that leads to one).
pub(super) fn is_folder(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// Every file below `folder`; refused when it has none.
pub(super) fn read(folder: &Path) -> Result<Vec<WrittenFragment>, CliError> {
    let mut walk = Walk {
        root: folder,
        fragments: Vec::new(),
    };
    walk.read_folder(folder)?;
    if walk.fragments.is_empty() {
        return Err(no_files(folder));
    }
    walk.fragments
        .sort_by(|one, other| one.path.cmp(&other.path));
    Ok(walk.fragments)
}

struct Walk<'a> {
    root: &'a Path,
    fragments: Vec<WrittenFragment>,
}

impl Walk<'_> {
    fn read_folder(&mut self, folder: &Path) -> Result<(), CliError> {
        let entries = fs::read_dir(folder).map_err(|error| CliError::io("read", folder, &error))?;
        for entry in entries {
            let entry = entry.map_err(|error| CliError::io("read", folder, &error))?;
            self.read_entry(&entry.path())?;
        }
        Ok(())
    }

    fn read_entry(&mut self, path: &Path) -> Result<(), CliError> {
        let metadata =
            fs::symlink_metadata(path).map_err(|error| CliError::io("read", path, &error))?;
        let kind = metadata.file_type();
        if kind.is_symlink() {
            return Err(symbolic_link(path));
        }
        if kind.is_dir() {
            return self.read_folder(path);
        }
        if !kind.is_file() {
            return Err(not_a_file(path));
        }
        let fragment = self.read_file(path, &metadata)?;
        self.fragments.push(fragment);
        Ok(())
    }

    fn read_file(&self, path: &Path, metadata: &Metadata) -> Result<WrittenFragment, CliError> {
        let bytes = fs::read(path).map_err(|error| CliError::io("read", path, &error))?;
        Ok(WrittenFragment {
            path: self.relative(path)?,
            bytes,
            executable: is_executable(metadata),
        })
    }

    /// The path in the folder, `/`-separated; a name that is not UTF-8 cannot be a target.
    fn relative(&self, path: &Path) -> Result<String, CliError> {
        let relative = path.strip_prefix(self.root).unwrap_or(path);
        let names: Option<Vec<&str>> = relative
            .components()
            .map(|component| component.as_os_str().to_str())
            .collect();
        names
            .map(|names| names.join("/"))
            .ok_or_else(|| unnamed(path))
    }
}

fn no_files(folder: &Path) -> CliError {
    CliError::Failed(format!(
        "the folder {} has no files; nothing was written",
        shown(folder)
    ))
}

fn symbolic_link(path: &Path) -> CliError {
    CliError::Failed(format!(
        "{} is a symbolic link, which ctxm does not follow; nothing was written",
        shown(path)
    ))
}

fn not_a_file(path: &Path) -> CliError {
    CliError::Failed(format!(
        "{} is neither a file nor a folder; nothing was written",
        shown(path)
    ))
}

fn unnamed(path: &Path) -> CliError {
    CliError::Failed(format!(
        "cannot name a fragment after {}, whose path is not UTF-8; nothing was written",
        shown(path)
    ))
}

#[cfg(test)]
mod tests;
