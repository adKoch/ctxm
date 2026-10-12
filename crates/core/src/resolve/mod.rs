//! Marking a conflict done (ADR-004, ADR-014): an update leaves a file conflicted, the user fixes
//! it, and `resolve` clears the lock's `conflicted` flag. ctxm never decides on its own that a
//! conflict is resolved: only a file the user names, and only once the markers ctxm wrote are
//! gone. The user fixes the file on disk (`plan_resolve`), or hands over the fixed content, which
//! is written with the lock (`plan_resolve_with_content`, the local server's editor). Pure: the
//! caller writes `ResolvePlan::write_plan` through the `ProjectFiles` port.

mod error;
mod identity;
mod markers;
mod plan;
mod written;

#[cfg(test)]
mod tests;

pub use error::ResolveError;
pub use markers::{find_marker, Marker};
pub use plan::ResolvePlan;

use crate::history::{
    compose_update, load_history, render_lock, History, ManagedFile, ProjectFile, ProjectFiles,
    UpdatedFiles,
};

use identity::{identify, ResolveInputs};
use written::FileWrite;

/// Plans marking `path` (exactly as the lock lists it) resolved as the file on disk is: only the
/// lock changes. Refused when the project has no history, the lock does not list the path, the
/// file is not conflicted, it cannot be read, or a marker is still in it. A conflicted file that
/// is missing (the user deleted it, or an update's modify/delete conflict left it deleted) has
/// no markers and can be resolved.
pub fn plan_resolve(files: &dyn ProjectFiles, path: &str) -> Result<ResolvePlan, ResolveError> {
    plan(files, path, None)
}

/// Plans marking `path` resolved with `content` the user wrote: the file gets the content and
/// the lock loses the flag, in one plan. The refusals are `plan_resolve`'s, in its order, with
/// the markers looked for in `content` instead of the file on disk (which must still be
/// readable: a symlink is never written through). A missing file is created with the executable
/// flag the lock records for it; an existing one keeps its own.
pub fn plan_resolve_with_content(
    files: &dyn ProjectFiles,
    path: &str,
    content: &[u8],
) -> Result<ResolvePlan, ResolveError> {
    plan(files, path, Some(content))
}

fn plan(
    files: &dyn ProjectFiles,
    path: &str,
    content: Option<&[u8]>,
) -> Result<ResolvePlan, ResolveError> {
    let history = load_history(files)?.ok_or(ResolveError::NotManaged)?;
    let managed = conflicted_file(&history, path)?;
    let before = read_without_markers(files, path, content)?;
    let file = FileWrite::new(managed, before.as_ref(), content);
    let after = without_conflict(&history, path);
    let write_plan = file.added_to(compose_update(&after, &UpdatedFiles::default())?, path)?;
    let id = identify(&ResolveInputs {
        path,
        lock_before: &render_lock(&history)?,
        before: before.as_ref(),
        content,
        write_plan: &write_plan,
    });
    Ok(ResolvePlan {
        id,
        path: path.to_string(),
        before,
        file,
        write_plan,
        conflicts_left: after.files.iter().filter(|file| file.conflicted).count(),
    })
}

/// The file as the lock lists it, which must be conflicted.
fn conflicted_file<'a>(history: &'a History, path: &str) -> Result<&'a ManagedFile, ResolveError> {
    let file = history
        .file(path)
        .ok_or_else(|| ResolveError::NotListed(path.to_string()))?;
    if !file.conflicted {
        return Err(ResolveError::NotConflicted(path.to_string()));
    }
    Ok(file)
}

/// The file on disk, read even when `content` replaces it (a symlink is refused, never written
/// through), once no marker is left in what the file will hold.
fn read_without_markers(
    files: &dyn ProjectFiles,
    path: &str,
    content: Option<&[u8]>,
) -> Result<Option<ProjectFile>, ResolveError> {
    let before = files.read(path).map_err(ResolveError::Unreadable)?;
    let kept = before.as_ref().map(|file| file.bytes.as_slice());
    check_no_markers(path, content.or(kept))?;
    Ok(before)
}

fn check_no_markers(path: &str, bytes: Option<&[u8]>) -> Result<(), ResolveError> {
    match bytes.and_then(find_marker) {
        None => Ok(()),
        Some(marker) => Err(ResolveError::MarkersLeft {
            path: path.to_string(),
            marker,
        }),
    }
}

fn without_conflict(history: &History, path: &str) -> History {
    let mut after = history.clone();
    let resolved = after.files.iter_mut().filter(|file| file.path == path);
    resolved.for_each(|file| file.conflicted = false);
    after
}
