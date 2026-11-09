//! Which format handler a target gets, and its merge type when the template sets none (ADR-006,
//! ADR-011). The format comes from the target's extension, letter case ignored.

use crate::handler::FormatHandler;
use crate::merge_type::MergeType;
use crate::{JsonHandler, MarkdownHandler, TextHandler, TomlHandler, WholeFileHandler};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Markdown,
    Toml,
    Json,
    /// Plain text when both sides are UTF-8, whole-file otherwise, so a binary file is never
    /// treated as lines.
    Other,
}

/// The handler that combines `fragment` onto `existing` at `target`.
pub(crate) fn handler_for(
    target: &str,
    existing: &[u8],
    fragment: &[u8],
) -> Box<dyn FormatHandler> {
    match format_of(target) {
        Format::Markdown => Box::new(MarkdownHandler),
        Format::Toml => Box::new(TomlHandler),
        Format::Json => Box::new(JsonHandler),
        Format::Other if is_text(existing) && is_text(fragment) => Box::new(TextHandler),
        Format::Other => Box::new(WholeFileHandler),
    }
}

/// The merge type used when the template sets none and the target exists; `None` means the
/// fragment is skipped with a warning (ADR-011).
pub(crate) fn default_merge_type(target: &str) -> Option<MergeType> {
    match format_of(target) {
        Format::Markdown => Some(MergeType::MarkdownMerge),
        Format::Toml => Some(MergeType::TomlMerge),
        Format::Json => Some(MergeType::JsonMerge),
        Format::Other => None,
    }
}

fn format_of(target: &str) -> Format {
    let name = target.rsplit('/').next().unwrap_or(target);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    match extension.map(str::to_ascii_lowercase).as_deref() {
        Some("md" | "markdown") => Format::Markdown,
        Some("toml") => Format::Toml,
        Some("json") => Format::Json,
        _ => Format::Other,
    }
}

fn is_text(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}
