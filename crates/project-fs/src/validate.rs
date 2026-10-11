//! Everything that can be refused before the first byte is written.

use std::collections::HashSet;
use std::fs::Metadata;
use std::io;
use std::path::Path;

use ctxm_core::history::{ProjectError, WritePlan};

use crate::error::failed;
use crate::identity::FileId;
use crate::walk::{inspect, Found};

/// Refuses a plan that passes through a symlink, puts a file where a folder is (or the other
/// way round), changes a read-only file, or changes one existing file twice under two names.
pub(crate) fn validate(root: &Path, plan: &WritePlan) -> Result<(), ProjectError> {
    let mut seen = HashSet::new();
    for change in plan.changes() {
        if let Found::File(metadata) = inspect(root, &change.path)? {
            refuse_read_only(&change.path, &metadata)?;
            refuse_second_name(&mut seen, &change.path, &metadata)?;
        }
    }
    Ok(())
}

/// A file the user made read-only is theirs to unlock; a rename would silently get past it.
fn refuse_read_only(path: &str, metadata: &Metadata) -> Result<(), ProjectError> {
    if !metadata.permissions().readonly() {
        return Ok(());
    }
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    Err(failed(path, &denied))
}

fn refuse_second_name(
    seen: &mut HashSet<FileId>,
    path: &str,
    metadata: &Metadata,
) -> Result<(), ProjectError> {
    match FileId::of(metadata) {
        Some(id) if !seen.insert(id) => Err(ProjectError::DuplicatePath(path.to_string())),
        _ => Ok(()),
    }
}
