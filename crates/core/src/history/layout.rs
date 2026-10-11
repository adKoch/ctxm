//! Where the history lives inside a project (`.ctxm/`, ADR-004).

const HISTORY_FOLDER: &str = ".ctxm";
pub const LOCK_PATH: &str = ".ctxm/ctxm.lock";

/// The two stored copies kept per managed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyKind {
    /// The file before the first apply.
    Base,
    /// The output of the last apply.
    Rendered,
}

/// The project path of a stored copy of the managed file at `path`.
pub fn copy_path(kind: CopyKind, path: &str) -> String {
    let folder = match kind {
        CopyKind::Base => "base",
        CopyKind::Rendered => "rendered",
    };
    format!("{HISTORY_FOLDER}/{folder}/{path}")
}

/// Whether a project path is inside `.ctxm/`. A managed file there could overwrite the history,
/// so none may be; the comparison ignores case for case-insensitive file systems.
pub(super) fn is_in_history_folder(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or_default();
    first.eq_ignore_ascii_case(HISTORY_FOLDER)
}
