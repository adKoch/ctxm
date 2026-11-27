//! Where the history lives inside a project (`.ctxm/`, ADR-004).

const HISTORY_FOLDER: &str = ".ctxm";
pub const LOCK_PATH: &str = ".ctxm/ctxm.lock";
/// The project's draft (REQ-009 §2.3, ADR-022 §4); its own fragments are stored beside it.
pub const DRAFT_PATH: &str = ".ctxm/draft/draft.toml";
/// The project's own layer once a draft is applied (REQ-009 §2a.7–2a.8); each fragment's content
/// is stored at `own_layer_content_path`.
pub const OWN_LAYER_PATH: &str = ".ctxm/own.toml";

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

/// The project path where the applied own layer stores the content of its fragment for `target`.
pub fn own_layer_content_path(target: &str) -> String {
    format!("{HISTORY_FOLDER}/own/{target}")
}

/// Where a plan read the own fragments' content: an error points the user there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnFolder {
    /// The draft's, while a draft is applied or previewed (`own_fragment_path`).
    Draft,
    /// The applied layer's, for every other plan (`own_layer_content_path`).
    Applied,
}

impl OwnFolder {
    /// The project path of the content of the own fragment for `target`.
    pub fn content_path(self, target: &str) -> String {
        match self {
            Self::Draft => own_fragment_path(target),
            Self::Applied => own_layer_content_path(target),
        }
    }
}

/// Whether a project path is inside `.ctxm/`. A managed file or a draft's target there could
/// overwrite the history, so none may be; the comparison ignores case for case-insensitive file
/// systems.
pub fn is_in_history_folder(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or_default();
    first.eq_ignore_ascii_case(HISTORY_FOLDER)
}
