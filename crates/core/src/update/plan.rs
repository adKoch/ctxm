//! The plan of an update: what happens to each file, the history that records it, and the write
//! plan the caller runs once the user agrees (ADR-004, ADR-008, ADR-014 §3).

use std::collections::BTreeMap;

use crate::apply::fragments::RenderedFragment;
use crate::apply::CodeRisk;
use crate::handler::Warning;
use crate::history::{
    compose_update, render_lock, AppliedTemplate, History, UpdatedFiles, WritePlan,
};
use crate::merge_type::MergeType;

use super::error::UpdateError;
use super::files::{FileUpdate, Record, Save};
use super::identity::{identify, UpdateInputs};
use super::UpdateRequest;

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

    /// The history after the update.
    pub fn history(&self) -> &History {
        &self.history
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
}

pub(super) fn compose(parts: Parts, updates: Vec<FileUpdate>) -> Result<UpdatePlan, UpdateError> {
    let mut history = parts.history;
    let mut saved = UpdatedFiles::default();
    let mut reviews = Vec::new();
    for update in updates {
        record(update.record, &mut history, &mut saved);
        reviews.push(update.review);
    }
    let history = history.sorted();
    let write_plan = compose_update(&history, &saved)?;
    let id = identify(&UpdateInputs {
        request: parts.request,
        lock_before: &render_lock(&parts.before)?,
        values: &history.values,
        fragments: parts.fragments,
        files: &reviews,
        write_plan: &write_plan,
    });
    Ok(UpdatePlan {
        id,
        files: reviews.into_iter().map(|review| review.file).collect(),
        history,
        write_plan,
    })
}

fn record(record: Record, history: &mut History, saved: &mut UpdatedFiles) {
    match record {
        Record::Managed { managed, save } => {
            history.files.push(managed);
            match save {
                Save::Written(file) => saved.written.push(file),
                Save::Untouched(copy) => saved.untouched.push(copy),
            }
        }
        Record::Held(managed) => history.files.push(managed),
        Record::Released(file) => saved.released.push(file),
        Record::NotManaged => {}
    }
}

/// `history` with `template` pinned to the request's commit and the request's values. The
/// template's files are left out, as each is recorded on its own.
pub(super) fn history_after(before: &History, request: &UpdateRequest) -> History {
    let pinned = AppliedTemplate {
        name: request.template.to_string(),
        source: request.source.to_string(),
        commit: request.commit.to_string(),
    };
    let others = before
        .templates
        .iter()
        .filter(|t| t.name != request.template);
    let files = before
        .files
        .iter()
        .filter(|f| !f.belongs_to(request.template));
    History {
        templates: others.cloned().chain([pinned]).collect(),
        values: values_after(before, request),
        files: files.cloned().collect(),
        folders: before.folders.clone(),
    }
}

/// The history's project values, overridden by the request's (ADR-007).
fn values_after(before: &History, request: &UpdateRequest) -> BTreeMap<String, String> {
    let mut values = before.values.clone();
    values.extend(request.values.clone());
    values
}
