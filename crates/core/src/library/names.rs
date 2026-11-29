//! How a refusal's message shows the outside text it holds (names, paths, a TOML parser's
//! message). One message is written once and shown in each form, and a cut name is cut at the
//! same character in each, so the forms differ only in how that text is shown.

use crate::library::paths::{cut_within, escaped, escaped_keeping_lines};

/// `Escaped` for a line of text (`Display`, ADR-008); `Raw` for a field its adapter escapes
/// itself, as a porcelain record does (`.claude/rules/cli.md` 5: escaped once); `OneLine` for a
/// line that holds a message with lines of its own (the library status's `unreadable` line).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Names {
    Escaped,
    Raw,
    OneLine,
}

impl Names {
    /// The text as it is, or escaped.
    pub(crate) fn shown(self, text: &str) -> String {
        match self {
            Self::Escaped | Self::OneLine => escaped(text),
            Self::Raw => text.to_string(),
        }
    }

    /// The text between backticks.
    pub(crate) fn quoted(self, text: &str) -> String {
        format!("`{}`", self.shown(text))
    }

    /// The text cut with `...` where its escapes would print more than `length` characters, so
    /// a huge input cannot flood a one-line message, even once a raw form is escaped.
    pub(crate) fn cut(self, text: &str, length: usize) -> String {
        match self {
            Self::Escaped | Self::OneLine => cut_within(text, length, escaped),
            Self::Raw => cut_within(text, length, str::to_string),
        }
    }

    /// A message with lines of its own (a TOML parse error quoting the source line): escaped,
    /// it keeps its line breaks; on one line, a line break is written `\n` and a backslash `\\`,
    /// so a written `\n` stays apart from one.
    pub(crate) fn with_lines(self, text: &str) -> String {
        match self {
            Self::Escaped => escaped_keeping_lines(text),
            Self::OneLine => escaped(text),
            Self::Raw => text.to_string(),
        }
    }
}
