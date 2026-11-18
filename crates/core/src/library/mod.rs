//! The library model: `template.toml`, flattening with join by link (one template or an ordered
//! list as one whole, ADR-022, with a project's own layer on top), what a template inherits
//! from (REQ-006), composing a template by link, by copy or both (ADR-017), authoring one from
//! scratch (ADR-019), and the ports that read and write the library (ADR-003, ADR-008, ADR-011).
//! The core reads templates only through `LibraryStore`; the git adapter implements it. The
//! `rendering` module fills the variables this one declares.

mod author;
mod copy;
mod entry;
mod error;
mod flatten;
mod flattened;
mod lineage;
mod manifest;
mod own;
mod paths;
mod store;
mod variables;
mod writer;

// Its test doubles are shared test support for every core test module.
#[cfg(test)]
pub(crate) mod tests;

pub use author::{
    plan_new_template, plan_template_edit, AuthorError, AuthorKind, AuthorPlan, AuthorRequest,
    AuthoredEntry, AuthoredFile, FragmentSource, PlannedEntry, WrittenFragment,
};
pub use copy::{
    compose, compose_copy, compose_link, ComposeError, ComposeRequest, ComposeSource, CopyError,
    CopyPlan, CopyRequest, LinkRequest, NewFragment,
};
pub use error::{EntryProblem, LibraryError};
pub use flatten::{flatten, flatten_list};
pub use flattened::{FlatEntry, Flattened};
pub use lineage::{lineage, Ancestor, AncestorKind, Lineage};
pub use manifest::{FragmentItem, Item, Manifest};
pub use own::{flatten_with_own, OWN_LAYER};
pub(crate) use paths::escaped_keeping_lines;
pub use paths::{check_relative, check_storable, escaped, PathProblem};
pub use store::{LibraryStore, StoreError};
pub(crate) use variables::problem_with;
pub use variables::VariableProblem;
pub use writer::{LibraryWriter, WriteError};
