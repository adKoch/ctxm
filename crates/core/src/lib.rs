//! The ctxm core. Its own code uses no adapter, filesystem, git, terminal or network crate
//! (ADR-002); transitive dependencies of an approved crate (`diffy`) are accepted.
//!
//! Format handlers combine a fragment with an existing file by merge type and merge updates three
//! ways (ADR-006, ADR-004). Rendering and history arrive with later tasks of release 0.1.

pub mod handler;
pub mod markdown;
pub mod merge;
pub mod merge_type;
pub mod text;
pub mod toml;
pub mod whole_file;

pub use handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, Warning,
    WarningKind,
};
pub use markdown::MarkdownHandler;
pub use merge::MergeOutcome;
pub use merge_type::MergeType;
pub use text::TextHandler;
pub use toml::TomlHandler;
pub use whole_file::WholeFileHandler;
