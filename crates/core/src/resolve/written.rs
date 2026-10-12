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
        let executable = match before {
            Some(file) => file.executable,
            None => change == ChangeKind::Create && managed.executable,
        };
        let bytes = match change {
            ChangeKind::Create | ChangeKind::Modify => content.map(<[u8]>::to_vec),
            ChangeKind::Unchanged | ChangeKind::Skip => None,
        };
        let risks = bytes
            .as_ref()
            .map_or_else(Vec::new, |bytes| risks_of(&managed.path, bytes, executable));
        Self {
            change,
            executable,
            bytes,
            risks,
        }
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

fn change_of(before: Option<&ProjectFile>, content: Option<&[u8]>) -> ChangeKind {
    match (before, content) {
        (_, None) => ChangeKind::Unchanged,
        (None, Some(_)) => ChangeKind::Create,
        (Some(file), Some(content)) if file.bytes == content => ChangeKind::Unchanged,
        (Some(_), Some(_)) => ChangeKind::Modify,
    }
}
