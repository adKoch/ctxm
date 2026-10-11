//! The library model: `template.toml`, flattening with join by link, and the port that reads the
//! library (ADR-003, ADR-008, ADR-011). The core reads templates only through `LibraryStore`;
//! the git adapter implements it. The `rendering` module fills the variables this one declares.

mod entry;
mod error;
mod flatten;
mod flattened;
mod manifest;
mod paths;
mod store;
mod variables;

#[cfg(test)]
mod tests;

pub use error::{EntryProblem, LibraryError};
pub use flatten::flatten;
pub use flattened::{FlatEntry, Flattened};
pub use manifest::{FragmentItem, Item, Manifest};
pub use paths::{check_relative, PathProblem};
pub use store::{LibraryStore, StoreError};
pub use variables::VariableProblem;
