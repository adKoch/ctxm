//! The merge type a file gets by its format when an author adds it without choosing one, such as
//! each file of a folder added at once (REQ-005 §2.3): the default an apply uses for its target
//! (ADR-011), written into the entry so the template says it.

use super::AuthoredFile;
use crate::apply::format::default_merge_type;

impl AuthoredFile {
    /// The merge type an apply uses for `target` when the entry sets none: `markdown-merge`,
    /// `toml-merge` or `json-merge` by its extension; `None` for any other file, which has no
    /// default (an apply skips it).
    pub fn format_merge_type(target: &str) -> Option<&'static str> {
        default_merge_type(target).map(|merge_type| merge_type.name())
    }
}

#[cfg(test)]
mod tests;
