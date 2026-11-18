//! A project's draft: the setup it is to have before it is applied (REQ-009 §2.3, §2a.2–2a.3,
//! §2a.7; ADR-022 §4). Stored in `.ctxm/draft/` through the `ProjectFiles` port, so drafting
//! writes nothing outside `.ctxm/`: `draft.toml` holds the ordered templates, the values, the
//! library commit and the own fragments' settings; each own fragment's content sits at
//! `own_fragment_path(target)`.

mod error;
mod format;
mod model;
mod store;
mod validate;

#[cfg(test)]
mod tests;

pub use error::DraftError;
pub use model::{Draft, OwnFragment};
pub use store::{compose_draft, compose_draft_removal, read_draft};
