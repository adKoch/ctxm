//! Marking a conflict done (ADR-004, ADR-014): an update leaves a file conflicted, the user fixes
//! it, and `resolve` clears the lock's `conflicted` flag. ctxm never decides on its own that a
//! conflict is resolved: only a file the user names, and only once the markers ctxm wrote are
//! gone. Pure: the caller writes `ResolvePlan::write_plan` through the `ProjectFiles` port.

mod error;
mod markers;

#[cfg(test)]
mod tests;

pub use error::ResolveError;
pub use markers::{find_marker, Marker};

use crate::history::{compose_update, load_history, ProjectFiles, UpdatedFiles, WritePlan};

/// What marking one file resolved writes: the lock alone, without the file's flag. No managed
/// file and no stored copy changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvePlan {
    write_plan: WritePlan,
    conflicts_left: usize,
}

impl ResolvePlan {
    pub fn write_plan(&self) -> &WritePlan {
        &self.write_plan
    }

    /// The files still conflicted once the plan is written (exit code 2 while any is left).
    pub fn conflicts_left(&self) -> usize {
        self.conflicts_left
    }
}

/// Plans marking `path` (exactly as the lock lists it) resolved. Refused when the project has no
/// history, the lock does not list the path, the file is not conflicted, a marker is still in
/// it, or it cannot be read. A conflicted file that is missing (the user deleted it, or an
/// update's modify/delete conflict left it deleted) has no markers and can be resolved.
pub fn plan_resolve(files: &dyn ProjectFiles, path: &str) -> Result<ResolvePlan, ResolveError> {
    let mut history = load_history(files)?.ok_or(ResolveError::NotManaged)?;
    let file = history
        .files
        .iter_mut()
        .find(|file| file.path == path)
        .ok_or_else(|| ResolveError::NotListed(path.to_string()))?;
    if !file.conflicted {
        return Err(ResolveError::NotConflicted(path.to_string()));
    }
    check_no_markers(files, path)?;
    file.conflicted = false;
    let conflicts_left = history.files.iter().filter(|file| file.conflicted).count();
    let write_plan = compose_update(&history, &UpdatedFiles::default())?;
    Ok(ResolvePlan {
        write_plan,
        conflicts_left,
    })
}

fn check_no_markers(files: &dyn ProjectFiles, path: &str) -> Result<(), ResolveError> {
    let Some(file) = files.read(path).map_err(ResolveError::Unreadable)? else {
        return Ok(());
    };
    match find_marker(&file.bytes) {
        None => Ok(()),
        Some(marker) => Err(ResolveError::MarkersLeft {
            path: path.to_string(),
            marker,
        }),
    }
}
