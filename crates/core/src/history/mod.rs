//! What ctxm recorded in a project: the history model with each template's pin, the
//! `.ctxm/ctxm.lock` format and the `ProjectFiles` port that writes a project's files all or
//! nothing (ADR-004, ADR-008, ADR-014).
//! Pure: the real file system is an adapter behind the port (TSK-028).

mod collision;
mod error;
mod folders;
mod instance;
mod layout;
mod lock;
mod model;
pub(crate) mod own;
mod pin;
mod plan;
mod port;
mod save;
mod store;
mod validate;

// Its test doubles are shared test support for every core test module.
#[cfg(test)]
pub(crate) mod tests;

pub use error::HistoryError;
pub use folders::{freed_folders, missing_folders};
pub use instance::{
    resolve_instance_index, AmbiguousInstance, InstanceParseError, InstanceReference,
    TemplateInstance,
};
pub use layout::{
    copy_path, is_in_history_folder, own_fragment_path, own_layer_content_path, CopyKind,
    OwnFolder, DRAFT_PATH, LOCK_PATH, OWN_LAYER_PATH,
};
pub use lock::{parse_lock, render_lock};
pub use model::{AppliedTemplate, History, ManagedFile};
pub(crate) use own::own_layer_defaults;
pub use own::{compose_own_layer, read_own_layer};
pub use pin::{
    check_version_pins, is_commit_id, is_full_commit_id, PinError, PinProblem, RecordedPin,
    TemplatePin,
};
pub use plan::{FileAction, FileChange, WritePlan};
pub use port::{ProjectError, ProjectFile, ProjectFiles};
pub use save::{
    compose_save, compose_unapply, compose_update, AppliedFile, BaseCopy, Release, ReleasedFile,
    RenderedCopy, UpdatedFiles,
};
pub use store::{load_history, read_base, read_rendered};
pub(crate) use validate::pin_problem;
