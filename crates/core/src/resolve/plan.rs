//! What marking one file resolved writes, and the review shown before it is written.

use super::identity::{identify, ResolveInputs};
use super::written::FileWrite;
use crate::apply::{ChangeKind, CodeRisk};
use crate::history::{ProjectFile, WritePlan};

/// The lock without the file's flag, and the content the user wrote when it differs from the
/// file on disk. No stored copy changes, so the file then shows as `modified` or `unchanged`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvePlan {
    pub(super) id: String,
    pub(super) path: String,
    pub(super) before: Option<ProjectFile>,
    pub(super) file: FileWrite,
    pub(super) write_plan: WritePlan,
    pub(super) conflicts_left: usize,
}

impl ResolvePlan {
    pub(super) fn new(inputs: ResolveInputs, file: FileWrite, conflicts_left: usize) -> Self {
        Self {
            id: identify(&inputs),
            path: inputs.path.to_string(),
            before: inputs.before,
            file,
            write_plan: inputs.write_plan,
            conflicts_left,
        }
    }

    /// Hex SHA-256 over the lock, the file on disk, the content and what is written: a write
    /// held to this identifier is the reviewed one (ADR-014).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The managed file, as the lock lists it.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// `Create` (the file is missing and content is given), `Modify` (the content differs from
    /// the file on disk) or `Unchanged` (only the lock is written); never `Skip`.
    pub fn change(&self) -> ChangeKind {
        self.file.change
    }

    /// The file on disk before the write; `None` when it is missing.
    pub fn before(&self) -> Option<&ProjectFile> {
        self.before.as_ref()
    }

    /// The bytes written to the file; `None` when it is left as it is.
    pub fn content(&self) -> Option<&[u8]> {
        self.file.bytes.as_deref()
    }

    /// The file's executable flag after the write: its own, or for a created file the flag the
    /// lock records; false for a missing file left deleted.
    pub fn executable(&self) -> bool {
        self.file.executable
    }

    /// Why the content can run code, as an apply marks that path, flag and content, also when it
    /// equals the file on disk; empty without content (`plan_resolve`).
    pub fn risks(&self) -> &[CodeRisk] {
        &self.file.risks
    }

    /// 1 when the file is written (`Create` or `Modify`) and can run code, else 0.
    pub fn code_running_changes(&self) -> usize {
        usize::from(self.file.runs_code_when_written())
    }

    pub fn write_plan(&self) -> &WritePlan {
        &self.write_plan
    }

    /// The files still conflicted once the plan is written (exit code 2 while any is left).
    pub fn conflicts_left(&self) -> usize {
        self.conflicts_left
    }
}
