//! The library's working tree during a save: the check that the user has no uncommitted work on
//! any path the save touches, and the writes that make the checkout match the new commit, with
//! their undo.

use std::fs;
use std::path::Path;

use ctxm_core::library::WriteError;
use git2::Index;

use super::changes::{new_files, Change};
use crate::library::FRAGMENTS;
use crate::placement::{occupied_in, Placement};
use crate::workdir::{Placed, Workdir};

use super::super::committed::read_without_symlinks;

/// Refuses (`Unsaved`) when a path the save touches differs from the tip in the index or on disk:
/// a changed, staged, untracked or symlinked file the save would overwrite or remove.
pub(super) fn refuse_if_unsaved(
    root: &Path,
    index: &Index,
    changes: &[Change<'_>],
) -> Result<(), WriteError> {
    for change in changes {
        if let Some(committed) = change.committed_entry() {
            refuse_if_changed(root, index, &committed)?;
        }
    }
    let new: Vec<Placement<'_>> = new_files(changes).collect();
    if let Some(path) = occupied_in(index, &new) {
        return Err(WriteError::Unsaved(path));
    }
    Workdir::new(Some(root))
        .ensure_free(&new)
        .map_err(|error| match error {
            WriteError::Occupied(path) => WriteError::Unsaved(path),
            other => other,
        })
}

fn refuse_if_changed(
    root: &Path,
    index: &Index,
    committed: &Placement<'_>,
) -> Result<(), WriteError> {
    let wanted = committed.index_entry();
    let staged = index.get_path(Path::new(&committed.path), 0);
    let staged_as_committed =
        staged.is_some_and(|entry| entry.id == wanted.id && entry.mode == wanted.mode);
    let on_disk = read_without_symlinks(root, &committed.path);
    let disk_as_committed = on_disk.as_deref() == Some(committed.bytes)
        && has_mode(&root.join(&committed.path), committed.executable);
    if staged_as_committed && disk_as_committed {
        return Ok(());
    }
    Err(WriteError::Unsaved(committed.path.clone()))
}

/// What the save changed on disk, so that a failed commit can put it back.
pub(super) struct Written<'c> {
    root: &'c Path,
    replaced: Vec<Placement<'c>>,
    placed: Placed,
}

/// Replaces and removes the tip's files, then places the new ones. On an error it undoes what it
/// did.
pub(super) fn write<'c>(
    root: &'c Path,
    changes: &'c [Change<'_>],
) -> Result<Written<'c>, WriteError> {
    let mut written = Written {
        root,
        replaced: Vec::new(),
        placed: Placed::default(),
    };
    for change in changes {
        let Some(committed) = change.committed_entry() else {
            continue;
        };
        written.replaced.push(committed);
        if let Err(error) = replace(root, change) {
            written.undo();
            // Raw: `WriteError` escapes the reason when it is printed.
            return Err(WriteError::Failed(format!("`{}`: {error}", change.path)));
        }
    }
    let new: Vec<Placement<'_>> = new_files(changes).collect();
    match Workdir::new(Some(root)).place(&new) {
        Ok(placed) => written.placed = placed,
        Err(error) => {
            written.undo();
            return Err(error);
        }
    }
    Ok(written)
}

impl Written<'_> {
    /// Best effort: removes the new files and their folders, then writes the tip's files back.
    pub fn undo(self) {
        self.placed.undo();
        for committed in &self.replaced {
            let _ = restore(self.root, committed);
        }
    }
}

fn replace(root: &Path, change: &Change<'_>) -> std::io::Result<()> {
    let target = root.join(&change.path);
    match &change.after {
        Some(after) => {
            fs::write(&target, after.bytes)?;
            apply_mode(&target, after.executable)
        }
        None => {
            fs::remove_file(&target)?;
            remove_empty_folders(root, &target);
            Ok(())
        }
    }
}

fn restore(root: &Path, committed: &Placement<'_>) -> std::io::Result<()> {
    let target = root.join(&committed.path);
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(&target, committed.bytes)?;
    apply_mode(&target, committed.executable)
}

/// As git does after a removal: folders left empty go, up to the fragments folder.
fn remove_empty_folders(root: &Path, removed: &Path) {
    let fragments = root.join(FRAGMENTS);
    let mut folders = removed.ancestors().skip(1);
    let _ = folders
        .by_ref()
        .take_while(|folder| *folder != fragments && fs::remove_dir(folder).is_ok())
        .count();
}

/// An execute bit wherever the file has the read bit (as git's checkout does), or none at all.
#[cfg(unix)]
fn apply_mode(target: &Path, executable: bool) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(target)?.permissions().mode();
    let wanted = match executable {
        true => mode | (mode & 0o444) >> 2,
        false => mode & !0o111,
    };
    fs::set_permissions(target, fs::Permissions::from_mode(wanted))
}

#[cfg(not(unix))]
fn apply_mode(_target: &Path, _executable: bool) -> std::io::Result<()> {
    Ok(())
}

/// Whether the file on disk is executable exactly when `executable` says so.
#[cfg(unix)]
fn has_mode(target: &Path, executable: bool) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::symlink_metadata(target).map(|found| found.permissions().mode());
    mode.is_ok_and(|mode| (mode & 0o111 != 0) == executable)
}

/// Where the platform has no executable permission, the disk cannot differ in it.
#[cfg(not(unix))]
fn has_mode(_target: &Path, _executable: bool) -> bool {
    true
}
