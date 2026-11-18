//! Where the history lives inside a project (`.ctxm/`, ADR-004).

const HISTORY_FOLDER: &str = ".ctxm";
pub const LOCK_PATH: &str = ".ctxm/ctxm.lock";
/// The project's draft (REQ-009 §2.3, ADR-022 §4); its own fragments are stored beside it.
pub const DRAFT_PATH: &str = ".ctxm/draft/draft.toml";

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

/// The project path where the draft stores the content of its own fragment for `target`.
pub fn own_fragment_path(target: &str) -> String {
    format!("{HISTORY_FOLDER}/draft/own/{target}")
}

/// Whether a project path is inside `.ctxm/`. A managed file or a draft's target there could
/// overwrite the history, so none may be; the comparison ignores case for case-insensitive file
/// systems.
pub fn is_in_history_folder(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or_default();
    first.eq_ignore_ascii_case(HISTORY_FOLDER)
}
