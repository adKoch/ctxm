//! The ctxm core. Its own code uses no adapter, filesystem, git, terminal or network crate
//! (ADR-002); transitive dependencies of an approved crate (`diffy`) are accepted.
//!
//! Format handlers combine a fragment with an existing file by strategy and merge updates three
//! ways (ADR-006, ADR-004). Rendering and history arrive with later tasks of release 0.1.

pub mod handler;
pub mod markdown;
pub mod merge;
pub mod strategy;
pub mod text;
pub mod toml;
pub mod whole_file;

pub use handler::{Combination, Combined, FormatHandler, HandlerError, Warning, WarningKind};
pub use markdown::MarkdownHandler;
pub use merge::MergeOutcome;
pub use strategy::Strategy;
pub use text::TextHandler;
pub use toml::TomlHandler;
pub use whole_file::WholeFileHandler;
