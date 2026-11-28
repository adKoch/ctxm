//! The plan of an update: what happens to each file, the history that records it, and the write
//! plan the caller runs once the user agrees (ADR-004, ADR-008, ADR-014 §3).

use crate::apply::fragments::RenderedFragment;
use crate::apply::CodeRisk;
use crate::handler::Warning;
use crate::history::{compose_update, render_lock, History, UpdatedFiles, WritePlan};
use crate::library::PlanClashes;
use crate::merge_type::MergeType;

use super::files::{FileUpdate, Review};
use super::identity::{identify, UpdateInputs};
use super::targets::Downgrade;
use super::whole::Recording;
use super::UpdateRequest;
use crate::apply::ApplyError;

/// What the update does to one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateChange {
    Create,
    /// New content or a new executable flag (also a file left with conflict markers).
    Modify,
    /// The file stays as it is: nothing new, or the user's version already holds the change.
    Unchanged,
    /// A new target where every fragment was skipped (see the warnings): left alone, not managed.
    Skip,
    /// The template dropped the file and the user never edited it: a file the apply created is
    /// removed, one that existed before goes back to how it was. No longer managed.
    Drop,
    /// The template dropped the file but the user edited or deleted it: left as it is and reported.
    /// A file that existed before the first apply stays managed with its stored original, so
    /// unapply can still restore it; one the apply created is no longer managed.
    Keep,
}

/// One file of the plan: the review content of an apply's `PlannedFile`, and whether it is left
/// conflicted.
#[derive(Debug, PartialEq, Eq)]
pub struct UpdatedFile {
    pub path: String,
    pub change: UpdateChange,
    /// The merge type the history records (for a dropped file, the one it had); `None` only for a
    /// skipped file.
    pub merge_type: Option<MergeType>,
    /// The file on disk before the update; `None` when it is absent.
    pub before: Option<Vec<u8>>,
    /// The file after the update; `None` when it is absent.
    pub content: Option<Vec<u8>>,
    pub executable: bool,
    /// Holds conflict markers (diff3 style), or the template changed a file the user deleted.
    pub conflicted: bool,
    /// Why the file after the update can run code; empty when it cannot.
    pub risks: Vec<CodeRisk>,
    pub warnings: Vec<Warning>,
}

#[derive(Debug)]
pub struct UpdatePlan {
    id: String,
    files: Vec<UpdatedFile>,
    history: History,
    write_plan: WritePlan,
    downgrades: Vec<Downgrade>,
    clashes: PlanClashes,
}

impl UpdatePlan {
    /// Hex SHA-256 of every input and output of the plan (ADR-014: `--yes` runs only the plan a
    /// `--dry-run` showed).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The targets in template order, then the dropped files in path order.
    pub fn files(&self) -> &[UpdatedFile] {
        &self.files
    }

    /// The files, taken out of the plan (a draft's preview shows them without the plan).
    pub(crate) fn into_files(self) -> Vec<UpdatedFile> {
        self.files
    }

    /// The history after the update.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// The templates the update moves to an older version, marked on their lines (REQ-010 h).
    pub fn downgrades(&self) -> &[Downgrade] {
        &self.downgrades
    }

    /// The clashes of the templates the plan reads, or why they could not be read: a warning
    /// beside the plan, which its identifier does not cover (its inputs are the same).
    pub fn clashes(&self) -> &PlanClashes {
        &self.clashes
    }

    /// Managed files, stored copies and the lock, for `ProjectFiles::write_all`.
    pub fn write_plan(&self) -> &WritePlan {
        &self.write_plan
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Warning> {
        self.files.iter().flat_map(|file| &file.warnings)
    }

    /// How many created, modified or restored files can run code (ADR-014).
    pub fn code_running_changes(&self) -> usize {
        let changes = [
            UpdateChange::Create,
            UpdateChange::Modify,
            UpdateChange::Drop,
        ];
        let changed = self
            .files
            .iter()
            .filter(|file| changes.contains(&file.change));
        changed.filter(|file| !file.risks.is_empty()).count()
    }

    /// How many files the update leaves conflicted (ADR-014: exit code 2 when any is left).
    pub fn conflicted_files(&self) -> usize {
        self.files.iter().filter(|file| file.conflicted).count()
    }

    /// The dropped files kept because the user edited or deleted them.
    pub fn kept_files(&self) -> impl Iterator<Item = &UpdatedFile> {
        self.files
            .iter()
            .filter(|file| file.change == UpdateChange::Keep)
    }
}

/// What the plan is composed of.
pub(super) struct Parts<'a> {
    pub request: &'a UpdateRequest<'a>,
    pub before: History,
    pub history: History,
    pub fragments: &'a [RenderedFragment],
    pub recording: Recording,
    pub clashes: PlanClashes,
}

pub(super) fn compose(parts: Parts, updates: Vec<FileUpdate>) -> Result<UpdatePlan, ApplyError> {
    let mut history = parts.history;
    let (saved, reviews) = record_all(updates, &mut history);
    let freed = parts.recording.finish(&parts.before, &mut history);
    let history = history.sorted();
    let downgrades = parts.recording.downgrades();
    let write_plan = compose_update(&history, &saved)?
        .removing_empty_folders(freed)?
        .adding(parts.recording.changes())?;
    let id = identify(&UpdateInputs {
        request: parts.request,
        lock_before: &render_lock(&parts.before)?,
        values: &history.values,
        fragments: parts.fragments,
        files: &reviews,
        write_plan: &write_plan,
    });
    Ok(UpdatePlan {
        id: parts.recording.identifier(id),
        files: reviews.into_iter().map(|review| review.file).collect(),
        history,
        write_plan,
        downgrades,
        clashes: parts.clashes,
    })
}

/// Each file into the history and the save; their reviews in the files' order.
fn record_all(updates: Vec<FileUpdate>, history: &mut History) -> (UpdatedFiles, Vec<Review>) {
    let mut saved = UpdatedFiles::default();
    let mut reviews = Vec::new();
    for update in updates {
        update.record.enter(history, &mut saved);
        reviews.push(update.review);
    }
    (saved, reviews)
}
