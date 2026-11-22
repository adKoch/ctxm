//! Why a library could not be opened.

use std::fmt;
use std::path::{Path, PathBuf};

use ctxm_core::library::escaped;

/// The adapter could not be opened; nothing was read. Paths and commits are printed `quoted`, so
/// a hostile name cannot forge terminal lines or escape sequences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// The path is not a git repository, or it could not be opened.
    NotARepository { path: PathBuf, reason: String },
    /// The repository has no commit with this id (or no commit at all for the current one).
    UnknownCommit { path: PathBuf, commit: String },
    /// The text is not a commit id: a pin is 4 to 40 hexadecimal digits, never a branch or a revision.
    NotACommitId { path: PathBuf, commit: String },
    /// A short id that starts several objects; a longer one is needed.
    AmbiguousCommit { path: PathBuf, commit: String },
}

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotARepository { path, reason } => write!(
                formatter,
                "{} is not a git repository: {}",
                quoted_path(path),
                quoted(reason)
            ),
            Self::UnknownCommit { path, commit } => write!(
                formatter,
                "the library {} has no commit {}",
                quoted_path(path),
                quoted(commit)
            ),
            Self::NotACommitId { path, commit } => write!(
                formatter,
                "{} is not a commit id (4 to 40 hexadecimal digits) for the library {}",
                quoted(commit),
                quoted_path(path)
            ),
            Self::AmbiguousCommit { path, commit } => {
                formatter.write_str(&ambiguous_commit(commit, Some(path)))
            }
        }
    }
}

impl std::error::Error for OpenError {}

/// The refusal of an abbreviated commit id that fits several objects (`open_at`) or several
/// commits (`open_commit`), naming the library when the caller knows its path.
pub(crate) fn ambiguous_commit(commit: &str, library: Option<&Path>) -> String {
    let library = library.map(|path| format!(" {}", quoted_path(path)));
    format!(
        "the commit id {} is ambiguous in the library{}; use more digits",
        quoted(commit),
        library.unwrap_or_default()
    )
}

/// Text from the library or the user, for a message: in double quotes and escaped by the core's
/// one escaping function (ADR-014 §4), so it reads as `ctxm show` prints it.
pub(crate) fn quoted(text: &str) -> String {
    format!("\"{}\"", escaped(text))
}

/// A file system path for a message, like `quoted`. In a path that is not UTF-8, each invalid
/// byte sequence shows as U+FFFD, as in the CLI's own path messages.
pub(crate) fn quoted_path(path: &Path) -> String {
    quoted(&path.to_string_lossy())
}
