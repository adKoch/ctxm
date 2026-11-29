//! How a refusal's message shows the outside text it holds (names, paths, a TOML parser's
//! message). One message is written once and shown either way, so the two forms cannot drift.

use crate::library::paths::{escaped, escaped_keeping_lines, escaped_within};

/// `Escaped` for a line of text (`Display`, ADR-008); `Raw` for a field its adapter escapes
/// itself, as a porcelain record does (`.claude/rules/cli.md` 5: escaped once).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Names {
    Escaped,
    Raw,
}

impl Names {
    /// The text as it is, or escaped.
    pub(crate) fn shown(self, text: &str) -> String {
        match self {
            Self::Escaped => escaped(text),
            Self::Raw => text.to_string(),
        }
    }

    /// The text between backticks.
    pub(crate) fn quoted(self, text: &str) -> String {
        format!("`{}`", self.shown(text))
    }

    /// The text cut with `...` where it would print more than `length` characters, so a huge
    /// input cannot flood a one-line message. Escaped, the escapes count (`escaped_within`).
    pub(crate) fn cut(self, text: &str, length: usize) -> String {
        match self {
            Self::Escaped => escaped_within(text, length),
            Self::Raw => cut_raw(text, length),
        }
    }

    /// A message with lines of its own (a TOML parse error quoting the source line): escaped,
    /// it keeps its line breaks.
    pub(crate) fn with_lines(self, text: &str) -> String {
        match self {
            Self::Escaped => escaped_keeping_lines(text),
            Self::Raw => text.to_string(),
        }
    }
}

fn cut_raw(text: &str, length: usize) -> String {
    let start: String = text.chars().take(length).collect();
    match start.len() < text.len() {
        true => format!("{start}..."),
        false => start,
    }
}
