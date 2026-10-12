//! The plan of an unapply: what happens to each file, the history that is left, and the write
//! plan the caller runs once the user agrees (ADR-004, ADR-008, ADR-014 §3).

use std::fmt;

use crate::apply::CodeRisk;
use crate::history::{
    compose_unapply, freed_folders, render_lock, History, ManagedFile, WritePlan,
};
use crate::merge_type::MergeType;

use super::error::UnapplyError;
use super::file::{FileUnapply, Record};
use super::identity::{identify, UnapplyInputs};
use super::remaining::history_after;
use super::UnapplyRequest;

/// What the unapply does to one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnapplyChange {
    /// Written back to the original, with the user's edits where they merged cleanly.
    Restore,
    /// The apply created it and the user never edited it: removed.
    Remove,
    /// The file on disk already is what the unapply gives back; it is no longer managed.
    Unchanged,
    /// Left on disk as it is and reported.
    Keep(KeptReason),
}

/// Why a file is left as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptReason {
    /// The user's edits conflict with taking the template's part out. The original stays in
    /// `.ctxm/` and the file stays managed.
    Conflict,
    /// The user deleted a file that existed before the first apply. The original stays in
    /// `.ctxm/` and the file stays managed.
    Deleted,
    /// The apply created the file and the user edited it; it is no longer managed.
    CreatedAndEdited,
}

impl fmt::Display for KeptReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Conflict => "your edits conflict with removing the template's part",
            Self::Deleted => "you deleted the file",
            Self::CreatedAndEdited => "the template created the file and you edited it",
        })
    }
}

/// The executable flag of a file before the first apply, as the history knows it (ADR-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginalFlag {
    /// The apply created the file: there is no original.
    NoOriginal,
    /// Recorded at the first apply. A restore gives it back unless the user changed the flag
    /// after the apply (that change is kept); taking the original (`TakeOriginal`) always does.
    Recorded(bool),
    /// The lock predates the record (format version 1 or 2): the file keeps its own flag.
    Unknown,
}

impl OriginalFlag {
    pub(super) fn of(managed: &ManagedFile) -> Self {
        match (managed.has_base, managed.base_executable) {
            (false, _) => Self::NoOriginal,
            (true, Some(executable)) => Self::Recorded(executable),
            (true, None) => Self::Unknown,
        }
    }
}

impl fmt::Display for OriginalFlag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NoOriginal => "no original",
            Self::Recorded(true) => "executable",
            Self::Recorded(false) => "not executable",
            Self::Unknown => "unknown: the history predates it, so the file keeps its own flag",
        })
    }
}

/// One file of the plan: the review content of an apply's `PlannedFile`.
#[derive(Debug, PartialEq, Eq)]
pub struct UnappliedFile {
    pub path: String,
    pub change: UnapplyChange,
    /// The merge type the history recorded.
    pub merge_type: MergeType,
    /// The file on disk before the unapply; `None` when it is absent.
    pub before: Option<Vec<u8>>,
    /// The flag of the file on disk before the unapply; false when it is absent.
    pub executable_before: bool,
    /// The file after the unapply; `None` when it is absent.
    pub content: Option<Vec<u8>>,
    pub executable: bool,
    /// What the history knows of the original's flag.
    pub original_flag: OriginalFlag,
    /// Why the file after the unapply can run code; empty when it cannot.
    pub risks: Vec<CodeRisk>,
}

impl UnappliedFile {
    /// The restore leaves a file plain that is executable now: the review says the bit goes
    /// (ADR-016), as it says `EXECUTABLE` for a file left executable.
    pub fn clears_executable(&self) -> bool {
        self.change == UnapplyChange::Restore && self.executable_before && !self.executable
    }
}

#[derive(Debug)]
pub struct UnapplyPlan {
    id: String,
    files: Vec<UnappliedFile>,
    history: Option<History>,
    write_plan: WritePlan,
}

impl UnapplyPlan {
    /// Hex SHA-256 of every input and output of the plan (ADR-014: `--yes` runs only the plan a
    /// `--dry-run` showed).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The files the request covers, in path order.
    pub fn files(&self) -> &[UnappliedFile] {
        &self.files
    }

    /// The history after the unapply; `None` when nothing of it is left (`.ctxm/` emptied).
    pub fn history(&self) -> Option<&History> {
        self.history.as_ref()
    }

    /// Restored and removed files, stored copies and the lock, for `ProjectFiles::write_all`.
    pub fn write_plan(&self) -> &WritePlan {
        &self.write_plan
    }

    /// How many restored files can run code (ADR-014).
    pub fn code_running_changes(&self) -> usize {
        let restored = self
            .files
            .iter()
            .filter(|file| file.change == UnapplyChange::Restore);
        restored.filter(|file| !file.risks.is_empty()).count()
    }

    /// The files left as they are, to be reported.
    pub fn kept_files(&self) -> impl Iterator<Item = &UnappliedFile> {
        let kept = |file: &&UnappliedFile| matches!(file.change, UnapplyChange::Keep(_));
        self.files.iter().filter(kept)
    }
}

pub(super) fn compose(
    before: &History,
    request: UnapplyRequest,
    unapplied: Vec<FileUnapply>,
) -> Result<UnapplyPlan, UnapplyError> {
    let mut released = Vec::new();
    let mut reviews = Vec::new();
    for file in unapplied {
        if let Record::Released(file) = file.record {
            released.push(file);
        }
        reviews.push(file.review);
    }
    let mut history = history_after(before, request, &released);
    let freed = freed_folders(before, history.as_mut());
    let write_plan = compose_unapply(history.as_ref(), &released, freed)?;
    let id = identify(&UnapplyInputs {
        request,
        lock_before: &render_lock(before)?,
        files: &reviews,
        write_plan: &write_plan,
    });
    Ok(UnapplyPlan {
        id,
        files: reviews.into_iter().map(|review| review.file).collect(),
        history,
        write_plan,
    })
}
