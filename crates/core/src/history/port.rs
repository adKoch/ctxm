//! The port through which the core reads and writes a project's files (ADR-002, ADR-004, ADR-008).

use std::fmt;

use super::plan::WritePlan;
use crate::library::{escaped, PathProblem};

/// A file of the project as the port reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFile {
    pub bytes: Vec<u8>,
    pub executable: bool,
}

/// Read and write access to one project's files, `.ctxm/` included. The file-system adapter
/// implements it (TSK-028). Paths are relative to the project and in the canonical form of
/// `check_relative`; an implementation refuses any other with `ProjectError::UnsafePath`.
///
/// It also refuses, for every read and write, a path that passes through a symlink at any
/// point, whether the link leads outside the project or stays inside it
/// (`ProjectError::ThroughSymlink`). The last component counts: a managed file that is itself a
/// symlink (`CLAUDE.md -> AGENTS.md`) is neither read through, which could pull in a file from
/// outside the project, nor replaced, which would turn the user's link into a plain file. A link such as `.ctxm -> .` or `docs -> .ctxm/base` would
/// send history files into project files, or managed files over stored copies, unseen by the
/// review (ADR-008). Only an adapter can see links. It likewise refuses two changes that
/// resolve to one file on its file system.
pub trait ProjectFiles {
    /// The file at this path, or `None` when nothing is there. A folder, or a path that passes
    /// through a file, is an error.
    fn read(&self, path: &str) -> Result<Option<ProjectFile>, ProjectError>;

    /// Whether a folder is at this path; false when nothing is there. A file there or on the
    /// way is `NotAFile`, a symlink `ThroughSymlink`. An apply asks it to record the folders it
    /// creates, which an unapply removes again (DEF-002).
    fn is_folder(&self, path: &str) -> Result<bool, ProjectError>;

    /// Applies every change of the plan, or none: when any step fails, every file the call
    /// touched is back as it was (ADR-004). The adapter checks all paths before the first write.
    /// If restoring itself fails, the error is `RollbackFailed` and names a file left changed.
    /// Only after every change succeeded, it removes the plan's `empty_folders` that are empty.
    fn write_all(&mut self, plan: &WritePlan) -> Result<(), ProjectError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    UnsafePath {
        path: String,
        problem: PathProblem,
    },
    /// The path passes through a symlink (in the project or in `.ctxm/`), where it leads.
    ThroughSymlink(String),
    /// Two changes of one plan name the same file.
    DuplicatePath(String),
    /// One change needs a folder where another puts a file.
    Overlap(String),
    /// A folder is where a file is read or written, or a file is where a folder is needed.
    NotAFile(String),
    /// The file system refused to read the file; a read changes nothing.
    ReadFailed {
        path: String,
        message: String,
    },
    /// The file system refused a step; the plan was rolled back.
    Failed {
        path: String,
        message: String,
    },
    /// A step failed and restoring failed too: `path` was left changed.
    RollbackFailed {
        path: String,
        message: String,
    },
}

impl fmt::Display for ProjectError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsafePath { path, problem } => {
                write!(formatter, "path `{}` is refused: {problem}", escaped(path))
            }
            Self::ThroughSymlink(path) => write!(
                formatter,
                "path `{}` passes through a symlink, which ctxm never follows",
                escaped(path)
            ),
            Self::DuplicatePath(path) => {
                write!(formatter, "the plan changes `{}` twice", escaped(path))
            }
            Self::Overlap(path) => write!(
                formatter,
                "the plan needs `{}` to be both a file and a folder",
                escaped(path)
            ),
            Self::NotAFile(path) => write!(formatter, "`{}` is not a file", escaped(path)),
            Self::ReadFailed { path, message } => write!(
                formatter,
                "could not read `{}`: {}",
                escaped(path),
                escaped(message)
            ),
            Self::Failed { path, message } => write!(
                formatter,
                "could not write `{}`, nothing was changed: {}",
                escaped(path),
                escaped(message)
            ),
            Self::RollbackFailed { path, message } => write!(
                formatter,
                "could not write, and could not restore `{}`, which is left changed: {}",
                escaped(path),
                escaped(message)
            ),
        }
    }
}

impl std::error::Error for ProjectError {}
