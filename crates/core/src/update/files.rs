//! What the update does to each file: targets of the new render in the whole's order, then the
//! managed files no template writes any more, in the history's order.

use std::collections::BTreeSet;

use crate::apply::targets::Target;
use crate::history::{
    AppliedFile, History, ManagedFile, ProjectFile, ProjectFiles, ReleasedFile, RenderedCopy,
};

use super::error::UpdateError;
use super::plan::UpdatedFile;
use super::writers::Writers;
use super::{kept, new_target, released};

/// One file of the update: what the history and the save get, and its review.
pub(super) struct FileUpdate {
    pub record: Record,
    pub review: Review,
}

/// What the review shows of one file, and what it was worked out from (for the plan's
/// identifier).
pub(super) struct Review {
    pub file: UpdatedFile,
    pub inputs: FileInputs,
}

pub(super) enum Record {
    /// Managed after the update.
    Managed { managed: ManagedFile, save: Save },
    /// Managed before and after, recorded as it was: nothing is saved.
    Held(ManagedFile),
    /// Managed before, not after.
    Released(ReleasedFile),
    /// A new target where no fragment took effect: left alone, as an apply leaves it.
    NotManaged,
}

pub(super) enum Save {
    Written(AppliedFile),
    Untouched(RenderedCopy),
}

/// What a file's update was worked out from, besides the fragments.
pub(super) struct FileInputs {
    pub path: String,
    /// The file on disk.
    pub current: Option<ProjectFile>,
    /// The stored rendered copy, for a file managed before.
    pub stored_rendered: Option<Vec<u8>>,
    /// The file the new fragments were combined onto: the stored base, or the file on disk.
    pub combined_onto: Option<ProjectFile>,
}

/// The history and the project as the update reads them, and which templates write each target
/// now. Every managed file belongs to one of the project's templates, all of which move.
pub(super) struct Before<'a> {
    pub project: &'a dyn ProjectFiles,
    pub history: &'a History,
    pub writers: &'a Writers,
}

impl Before<'_> {
    /// The templates `path` belongs to after the update.
    pub fn templates_of(&self, path: &str) -> Vec<String> {
        self.writers.templates_of(path, self.history.file(path))
    }
}

pub(super) fn decide(before: &Before, theirs: Vec<Target>) -> Result<Vec<FileUpdate>, UpdateError> {
    let targets: BTreeSet<String> = theirs.iter().map(|target| target.path.clone()).collect();
    let mut updates = Vec::new();
    for target in theirs {
        updates.push(decide_target(before, target)?);
    }
    for managed in &before.history.files {
        if !targets.contains(&managed.path) {
            updates.push(released::release(before.project, managed, Vec::new())?);
        }
    }
    Ok(updates)
}

/// A managed target whose fragments all skipped now is not the whole's any more: released.
fn decide_target(before: &Before, target: Target) -> Result<FileUpdate, UpdateError> {
    match before.history.file(&target.path) {
        Some(managed) if target.merge_type.is_some() => kept::update(before, managed, target),
        Some(managed) => released::release(before.project, managed, target.warnings),
        None => Ok(new_target::plan(before.templates_of(&target.path), target)),
    }
}
