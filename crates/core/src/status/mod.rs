//! What changed in a project since ctxm wrote it (ADR-004, ADR-014 §2): each managed file on
//! disk (`current`) against its stored `rendered` copy. Local edits are `diff(rendered, current)`.
//! Pure: every file is read through the `ProjectFiles` port, and nothing is written.

mod change;
mod diff;
mod versions;

#[cfg(test)]
mod tests;

pub use change::ChangeSides;
pub use diff::local_diff;
pub use versions::{
    project_versions, ClashEntry, ClashGroup, ProjectVersions, ProjectVersionsError, ProjectWarning,
};

use crate::history::{
    load_history, read_rendered, AppliedTemplate, HistoryError, ManagedFile, ProjectError,
    ProjectFiles,
};

/// How a managed file on disk compares with what ctxm last wrote. Only the content counts: the
/// executable bit is not compared, as an apply never removes one the file already had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileState {
    /// The lock records the file as conflicted: an update left a conflict in it that only
    /// `resolve` marks done (ADR-004). It wins over what is on disk, so a conflict never shows
    /// as a mere edit.
    Conflicted,
    Unchanged,
    Modified,
    Missing,
    /// The file cannot be read: it is a symlink (never followed, ADR-008), a folder, or the read
    /// failed. The error says which.
    Unreadable(ProjectError),
}

impl FileState {
    /// The state's word in output and porcelain records.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Conflicted => "conflicted",
            Self::Unchanged => "unchanged",
            Self::Modified => "modified",
            Self::Missing => "missing",
            Self::Unreadable(_) => "unreadable",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStatus {
    pub file: ManagedFile,
    pub state: FileState,
}

/// The applied templates and every managed file's state, in the lock's order (by path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatus {
    pub templates: Vec<AppliedTemplate>,
    pub files: Vec<FileStatus>,
}

impl ProjectStatus {
    /// The files left conflicted (exit code 2 while any is left).
    pub fn conflicted_files(&self) -> usize {
        let conflicted = |file: &&FileStatus| file.state == FileState::Conflicted;
        self.files.iter().filter(conflicted).count()
    }
}

/// The file on disk, as far as it could be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Current {
    Bytes(Vec<u8>),
    Missing,
    Unreadable(ProjectError),
}

/// One managed file: what ctxm wrote and what is on disk now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub path: String,
    pub rendered: Vec<u8>,
    pub current: Current,
}

impl Comparison {
    pub fn state(&self) -> FileState {
        match &self.current {
            Current::Bytes(bytes) if *bytes == self.rendered => FileState::Unchanged,
            Current::Bytes(_) => FileState::Modified,
            Current::Missing => FileState::Missing,
            Current::Unreadable(error) => FileState::Unreadable(error.clone()),
        }
    }
}

/// The project's status, or `None` when it has no `.ctxm/ctxm.lock` (not managed by ctxm). A
/// lock that cannot be read, or a missing `rendered` copy, is an error: a broken history is
/// reported, never guessed.
pub fn project_status(files: &dyn ProjectFiles) -> Result<Option<ProjectStatus>, HistoryError> {
    let Some(history) = load_history(files)? else {
        return Ok(None);
    };
    let statuses = history
        .files
        .iter()
        .map(|file| file_status(files, file))
        .collect::<Result<_, _>>()?;
    Ok(Some(ProjectStatus {
        templates: history.templates,
        files: statuses,
    }))
}

fn file_status(files: &dyn ProjectFiles, file: &ManagedFile) -> Result<FileStatus, HistoryError> {
    // The rendered copy is read for a conflicted file too: a broken history is an error.
    let compared = compare(files, file)?.state();
    let state = if file.conflicted {
        FileState::Conflicted
    } else {
        compared
    };
    Ok(FileStatus {
        file: file.clone(),
        state,
    })
}

/// Reads the stored `rendered` copy (an error when it is missing or unreadable: the history is
/// broken) and the file on disk (whose problems are its state, not an error).
pub fn compare(files: &dyn ProjectFiles, file: &ManagedFile) -> Result<Comparison, HistoryError> {
    let rendered = read_rendered(files, file)?;
    let current = match files.read(&file.path) {
        Ok(Some(found)) => Current::Bytes(found.bytes),
        Ok(None) => Current::Missing,
        Err(error) => Current::Unreadable(error),
    };
    Ok(Comparison {
        path: file.path.clone(),
        rendered,
        current,
    })
}
