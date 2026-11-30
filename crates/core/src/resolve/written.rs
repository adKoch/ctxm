//! What a resolution does to the managed file itself, in the apply's words, and the write plan
//! that does it together with the lock.

use crate::apply::{risks_of, ChangeKind, CodeRisk};
use crate::history::{FileChange, HistoryError, ManagedFile, ProjectFile, WritePlan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FileWrite {
    pub change: ChangeKind,
    /// The file's flag after the write.
    pub executable: bool,
    /// What is written; `None` when the file is left as it is.
    pub bytes: Option<Vec<u8>>,
    /// Why the content, with that flag, can run code, as an apply marks every planned file
    /// (written or unchanged); none without content.
    pub risks: Vec<CodeRisk>,
}

impl FileWrite {
    /// Content equal to the file on disk, or none, leaves the file as it is. A missing file is
    /// created with the flag the lock records; an existing one keeps its own.
    pub fn new(
        managed: &ManagedFile,
        before: Option<&ProjectFile>,
        content: Option<&[u8]>,
    ) -> Self {
        let change = change_of(before, content);
        let executable = flag_after(managed, before, change);
        let risks = content.map_or_else(Vec::new, |content| {
            risks_of(&managed.path, content, executable)
        });
        Self {
            change,
            executable,
            bytes: written_bytes(change, content),
            risks,
        }
    }

    /// Whether the file is written and can run code: what a review counts as code-running.
    pub fn runs_code_when_written(&self) -> bool {
        self.bytes.is_some() && !self.risks.is_empty()
    }

    /// The lock's plan, plus the managed file when it is written.
    pub fn added_to(&self, lock_only: WritePlan, path: &str) -> Result<WritePlan, HistoryError> {
        let Some(bytes) = &self.bytes else {
            return Ok(lock_only);
        };
        let mut changes = lock_only.changes().to_vec();
        changes.push(FileChange::write(path, bytes.clone(), self.executable));
        Ok(WritePlan::new(changes)?)
    }
}

/// Every change `change_of` can answer: a resolution writes the file or leaves it, and never
/// skips one. The API's `ResolutionReview.change` lists the words of these, not of every
/// `ChangeKind`; `written/tests.rs` holds the list to what `change_of` answers.
pub const RESOLUTION_CHANGES: [ChangeKind; 3] = [
    ChangeKind::Create,
    ChangeKind::Modify,
    ChangeKind::Unchanged,
];

fn change_of(before: Option<&ProjectFile>, content: Option<&[u8]>) -> ChangeKind {
    match (before, content) {
        (_, None) => ChangeKind::Unchanged,
        (None, Some(_)) => ChangeKind::Create,
        (Some(file), Some(content)) if file.bytes == content => ChangeKind::Unchanged,
        (Some(_), Some(_)) => ChangeKind::Modify,
    }
}

fn flag_after(managed: &ManagedFile, before: Option<&ProjectFile>, change: ChangeKind) -> bool {
    match before {
        Some(file) => file.executable,
        None => change == ChangeKind::Create && managed.executable,
    }
}

fn written_bytes(change: ChangeKind, content: Option<&[u8]>) -> Option<Vec<u8>> {
    match change {
        ChangeKind::Create | ChangeKind::Modify => content.map(<[u8]>::to_vec),
        ChangeKind::Unchanged | ChangeKind::Skip => None,
    }
}

#[cfg(test)]
mod tests;
