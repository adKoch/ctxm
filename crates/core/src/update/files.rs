//! What the update does to each file: targets of the new render in the whole's order, then the
//! managed files no template writes any more, in the history's order. Taking a template out
//! gives those back as an unapply does (`GiveBack`).

use std::collections::BTreeSet;

use crate::apply::attribution::{marked_alike, LineMark};
use crate::apply::targets::{MarkedLines, Target};
use crate::apply::ApplyError;
use crate::history::{
    missing_folders, read_base, AppliedFile, History, ManagedFile, ProjectFile, ProjectFiles,
    ReleasedFile, RenderedCopy, UpdatedFiles,
};

use super::error::UpdateError;
use super::plan::{UpdateChange, UpdatedFile};
use super::writers::Writers;
use super::{kept, new_target, released};

/// One file of the update: what the history and the save get, and its review.
pub(crate) struct FileUpdate {
    pub record: Record,
    pub review: Review,
}

/// What the review shows of one file, and what it was worked out from (for the plan's
/// identifier).
pub(crate) struct Review {
    pub file: UpdatedFile,
    pub inputs: FileInputs,
}

pub(crate) enum Record {
    /// Managed after the update.
    Managed { managed: ManagedFile, save: Save },
    /// Managed before and after, recorded as it was: nothing is saved.
    Held(ManagedFile),
    /// Managed before, not after.
    Released(ReleasedFile),
    /// A new target where no fragment took effect: left alone, as an apply leaves it.
    NotManaged,
}

impl Record {
    /// Enters the file into the history after the update and into what is saved.
    pub(super) fn enter(self, history: &mut History, saved: &mut UpdatedFiles) {
        match self {
            Self::Managed { managed, save } => {
                history.files.push(managed);
                match save {
                    Save::Written(file) => saved.written.push(file),
                    Save::Untouched(copy) => saved.untouched.push(copy),
                }
            }
            Self::Held(managed) => history.files.push(managed),
            Self::Released(file) => saved.released.push(file),
            Self::NotManaged => {}
        }
    }
}

pub(crate) enum Save {
    Written(AppliedFile),
    Untouched(RenderedCopy),
}

/// What a file's update was worked out from, besides the fragments.
pub(crate) struct FileInputs {
    pub path: String,
    /// The file on disk.
    pub current: Option<ProjectFile>,
    /// The stored rendered copy, for a file managed before.
    pub stored_rendered: Option<Vec<u8>>,
    /// The file the new fragments were combined onto: the stored base, or the file on disk. A
    /// file given back (`GiveBack`) has no fragments: its stored base alone.
    pub combined_onto: Option<ProjectFile>,
}

/// How a managed file that no template of the whole writes any more leaves the project when a
/// template is taken out: the unapply's restore of one file (ADR-022 §2).
pub(crate) type GiveBack = fn(&dyn ProjectFiles, &ManagedFile) -> Result<FileUpdate, UpdateError>;

/// The history and the project as the update reads them, and which templates write each target
/// now. Every managed file belongs to one of the project's templates, all of which move.
pub(super) struct Before<'a> {
    pub project: &'a dyn ProjectFiles,
    pub history: &'a History,
    pub writers: &'a Writers,
    /// Set when a template is taken out; an update drops such a file instead (`released.rs`).
    pub give_back: Option<GiveBack>,
}

impl Before<'_> {
    /// The templates `path` belongs to after the update.
    pub fn templates_of(&self, path: &str) -> Vec<String> {
        self.writers.templates_of(path, self.history.file(path))
    }
}

/// One file of the update, and where each line of its content after the update comes from.
pub(crate) struct Decided {
    pub update: FileUpdate,
    /// One mark per line of the file's content after the update; none when it is absent.
    pub marks: Vec<LineMark>,
}

impl Decided {
    /// A file the whole writes: the marks of its content merged with the file on disk.
    fn merged(update: FileUpdate, theirs: &MarkedLines) -> Self {
        let content = update.review.file.content.as_deref();
        let marks = content.map(|merged| theirs.after_merge(merged));
        Self {
            marks: marks.unwrap_or_default(),
            update,
        }
    }

    /// A file no template of the whole writes: every line was in it already.
    fn unwritten(update: FileUpdate) -> Self {
        let content = update.review.file.content.as_deref();
        let marks = content.map(|kept| marked_alike(kept, &LineMark::Existing));
        Self {
            marks: marks.unwrap_or_default(),
            update,
        }
    }
}

pub(super) fn decide(before: &Before, theirs: Vec<Target>) -> Result<Vec<Decided>, UpdateError> {
    let targets: BTreeSet<String> = theirs.iter().map(|target| target.path.clone()).collect();
    let mut decided = Vec::new();
    for target in theirs {
        decided.push(decide_target(before, target)?);
    }
    for managed in &before.history.files {
        if !targets.contains(&managed.path) {
            decided.push(Decided::unwritten(leave(before, managed)?));
        }
    }
    Ok(decided)
}

fn decide_target(before: &Before, target: Target) -> Result<Decided, UpdateError> {
    let theirs = target.marked_lines();
    Ok(Decided::merged(update_target(before, target)?, &theirs))
}

/// A managed target whose fragments all skipped now is not the whole's any more: released.
fn update_target(before: &Before, target: Target) -> Result<FileUpdate, UpdateError> {
    match before.history.file(&target.path) {
        Some(managed) if target.merge_type.is_some() => kept::update(before, managed, target),
        Some(managed) => released::release(before.project, managed, target.warnings),
        None => Ok(new_target::plan(before.templates_of(&target.path), target)),
    }
}

/// A managed file no template of the whole writes any more.
fn leave(before: &Before, managed: &ManagedFile) -> Result<FileUpdate, UpdateError> {
    match before.give_back {
        Some(give_back) => give_back(before.project, managed),
        None => released::release(before.project, managed, Vec::new()),
    }
}

/// The new fragments go onto what an apply combined them onto: a managed file's stored base
/// (none when the apply created it), so a template that did not change renders the stored
/// `rendered` copy again; a new target's file on disk.
pub(super) fn combined_onto(
    reading: &Before,
    path: &str,
) -> Result<Option<ProjectFile>, ApplyError> {
    let Some(managed) = reading.history.file(path) else {
        return Ok(reading.project.read(path)?);
    };
    let base = read_base(reading.project, managed)?;
    Ok(base.map(|bytes| ProjectFile {
        bytes,
        executable: false,
    }))
}

/// The folders the update makes for the files it creates, recorded with the apply's, so that an
/// unapply removes them too (DEF-002).
pub(super) fn created_folders(
    project: &dyn ProjectFiles,
    files: &[Decided],
) -> Result<Vec<String>, UpdateError> {
    let created = files.iter().map(|decided| &decided.update.review.file);
    let created = created.filter(|file| file.change == UpdateChange::Create);
    Ok(missing_folders(
        project,
        created.map(|file| file.path.as_str()),
    )?)
}
