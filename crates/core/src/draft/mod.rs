//! A project's draft: the setup it is to have before it is applied (REQ-009 §2.3, §2a.2–2a.3,
//! §2a.7; ADR-022 §4). Stored in `.ctxm/draft/` through the `ProjectFiles` port, so drafting
//! writes nothing outside `.ctxm/`: `draft.toml` holds the ordered templates, the values, the
//! library commit and the own fragments' settings; each own fragment's content sits at
//! `own_fragment_path(target)`. A draft starts from the project (`start_draft`) and is previewed
//! with the planning every apply uses (`preview_draft`).

mod apply;
mod error;
mod format;
mod given;
mod model;
mod pinned;
mod pins;
mod preview;
mod start;
mod store;
mod validate;

#[cfg(test)]
mod tests;

pub use apply::{plan_draft, DraftPlan};
pub use error::DraftError;
pub use model::{Draft, DraftInstance, OwnFragment};
pub use pinned::{pin_for_draft, pin_instance_for_draft};
pub use preview::{preview_draft, DraftPreview, PreviewError, PreviewFile, PreviewRequest};
pub use start::start_draft;
pub use store::{compose_draft, compose_draft_removal, read_draft};
