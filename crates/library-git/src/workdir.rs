//! The library's working tree: the new files are written there too, so the checked-out files
//! match the new commit, and only there. Nothing already on disk is overwritten or followed.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use ctxm_core::library::WriteError;

use crate::placement::Placement;

/// The working tree of the repository, if it has one (a bare repository has none).
pub(crate) struct Workdir<'a>(Option<&'a Path>);

impl<'a> Workdir<'a> {
    pub fn new(root: Option<&'a Path>) -> Self {
        Self(root)
    }

    /// Refuses when a new file's path, or a folder on the way to it, is already used on disk by
    /// anything (a tracked or untracked file, a symlink even if it dangles).
    pub fn ensure_free(&self, files: &[Placement<'_>]) -> Result<(), WriteError> {
        let Some(root) = self.0 else { return Ok(()) };
        for file in files {
            if let Some(blocked) = blocked_by(root, &file.path) {
                return Err(WriteError::Occupied(blocked));
            }
        }
        Ok(())
    }

    /// Writes the files, creating the folders they need. On an error it removes what it made.
    pub fn place(&self, files: &[Placement<'_>]) -> Result<Placed, WriteError> {
        let mut placed = Placed::default();
        let Some(root) = self.0 else {
            return Ok(placed);
        };
        for file in files {
            if let Err(error) = place_one(root, file, &mut placed) {
                placed.undo();
                // Raw: `WriteError` escapes the reason when it is printed.
                return Err(WriteError::Failed(format!("`{}`: {error}", file.path)));
            }
        }
        Ok(placed)
    }
}

/// What `place` created, so that it can be taken back.
#[derive(Default)]
pub(crate) struct Placed {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl Placed {
    /// Removes the files and then the folders made, newest first; a folder that has gained other
    /// content in the meantime stays.
    pub fn undo(self) {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for folder in self.folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
    }
}

fn blocked_by(root: &Path, path: &str) -> Option<String> {
    let mut walked = root.to_path_buf();
    let mut relative = String::new();
    for segment in path.split('/') {
        walked.push(segment);
        relative = if relative.is_empty() {
            segment.to_string()
        } else {
            format!("{relative}/{segment}")
        };
        match fs::symlink_metadata(&walked) {
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Ok(found) if found.is_dir() && relative != path => {}
            _ => return Some(relative),
        }
    }
    None
}

fn place_one(root: &Path, file: &Placement<'_>, placed: &mut Placed) -> std::io::Result<()> {
    let target = root.join(&file.path);
    if let Some(parent) = target.parent() {
        make_folders(root, parent, placed)?;
    }
    // `create_new` fails if anything appeared at the path since the check.
    let mut created = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)?;
    placed.files.push(target.clone());
    created.write_all(file.bytes)?;
    if file.executable {
        make_executable(&target)?;
    }
    Ok(())
}

/// Adds an execute bit wherever the file already has the read bit, so the umask is respected as
/// git does when it checks out an executable. Where the platform has no executable permission
/// (Windows) the file is written as usual: the commit and the index still carry the mode, and the
/// checkout is a plain file.
#[cfg(unix)]
pub(crate) fn make_executable(target: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(target)?.permissions().mode();
    fs::set_permissions(
        target,
        fs::Permissions::from_mode(mode | (mode & 0o444) >> 2),
    )
}

#[cfg(not(unix))]
pub(crate) fn make_executable(_target: &Path) -> std::io::Result<()> {
    Ok(())
}

fn make_folders(root: &Path, folder: &Path, placed: &mut Placed) -> std::io::Result<()> {
    let missing: Vec<&Path> = folder
        .ancestors()
        .take_while(|ancestor| *ancestor != root && !ancestor.exists())
        .collect();
    for ancestor in missing.into_iter().rev() {
        fs::create_dir(ancestor)?;
        placed.folders.push(ancestor.to_path_buf());
    }
    Ok(())
}
