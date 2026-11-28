//! The ctxm core. Its own code uses no adapter, filesystem, git, terminal or network crate
//! (ADR-002); transitive dependencies of an approved crate (`diffy`) are accepted.
//!
//! Format handlers combine a fragment with an existing file by merge type and merge updates three
//! ways (ADR-006, ADR-004). The library model reads `template.toml` through the `LibraryStore`
//! port and flattens links (ADR-003). Rendering fills a fragment's variables (ADR-007).
//! A project's draft is stored in `.ctxm/` beside its history (ADR-022 §4).

pub mod apply;
mod byte_order_mark;
pub mod draft;
pub mod handler;
pub mod history;
mod identity;
pub mod json;
pub mod library;
mod line_ending;
pub mod markdown;
pub mod merge;
pub mod merge_type;
pub mod registry;
pub mod rendering;
pub mod resolve;
pub mod status;
pub mod text;
pub mod toml;
pub mod unapply;
pub mod update;
pub mod whole_file;
mod words;

pub use words::{clash_state_words, mark_words, pin_words};

pub use handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, Warning,
    WarningKind,
};
pub use json::JsonHandler;
pub use markdown::MarkdownHandler;
pub use merge::MergeOutcome;
pub use merge_type::MergeType;
pub use text::TextHandler;
pub use toml::TomlHandler;
pub use whole_file::WholeFileHandler;
