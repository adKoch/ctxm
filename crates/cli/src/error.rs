//! Everything that makes a command fail with exit code 1. Messages hold their text already
//! escaped where it came from a template or a path, so printing them is always safe.

use std::fmt;
use std::path::Path;

use ctxm_core::library::escaped;

use crate::reviewed_run::ReviewedRun;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// Neither `HOME` nor an absolute XDG directory is set.
    NoHomeDirectory,
    /// Neither `HOME` nor an absolute `XDG_DATA_HOME` is set, and the registry is needed.
    NoDataHome,
    /// The library location does not exist; `init` creates it.
    NoLibrary { path: String },
    /// `library init` found something at the location.
    LibraryExists { path: String },
    /// Stdout was closed by the reader (`ctxm templates | head`): exit 1 without a message.
    OutputClosed,
    /// Stdout was not open when ctxm started, so this run's review would reach nobody.
    OutputNotOpen(ReviewedRun),
    /// A failure with its own message: the library, the config file, the file system.
    Failed(String),
    /// A command line clap cannot understand: clap's statement, already escaped and cut, and the
    /// names of the command it was for, `ctxm` first, whose help the refusal points to.
    NotUnderstood {
        statement: String,
        command: Vec<String>,
    },
}

impl CliError {
    pub fn no_library(path: &Path) -> Self {
        Self::NoLibrary { path: shown(path) }
    }

    pub fn library_exists(path: &Path) -> Self {
        Self::LibraryExists { path: shown(path) }
    }

    /// A failure while doing `action` to `path`.
    pub fn io(action: &str, path: &Path, error: &dyn fmt::Display) -> Self {
        Self::Failed(format!("cannot {action} {}: {error}", shown(path)))
    }
}

/// The most of a reason a `note:` line shows, as much as a refusal shows of clap's statement.
const NOTE_REASON_LENGTH: usize = 300;

/// A message as the reason of a one-line note: on one line, cut as a refusal is cut, so a
/// library error quoting a long source line cannot flood stderr. The message is escaped already,
/// as every message is.
pub fn note_reason(message: &str) -> String {
    cut(&one_line(message), NOTE_REASON_LENGTH)
}

/// The text on one line: its line breaks become spaces, so a note made of a message that has
/// lines of its own (a parse error quoting the source) stays one (`.claude/rules/cli.md` 6).
fn one_line(text: &str) -> String {
    let parts = text.split(['\n', '\r']).map(str::trim);
    let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
    parts.join(" ")
}

/// The text escaped, cut after `length` characters with `...`, so an input from outside cannot
/// flood a one-line message (`.claude/rules/network-security.md` 3).
pub fn escaped_cut(text: &str, length: usize) -> String {
    escaped(&cut(text, length))
}

/// The text escaped, cut with `...` where it would print more than `length` characters: unlike
/// `escaped_cut` the cut counts the escapes (a bidi mark prints as the 8 characters of
/// `\u{202e}`), so a line promised to be at most `length` long is. An escape is kept whole or
/// left out.
pub fn escaped_within(text: &str, length: usize) -> String {
    let mut shown = String::new();
    let mut shown_length = 0;
    for character in text.chars() {
        let next = escaped(character.encode_utf8(&mut [0; 4]));
        shown_length += next.chars().count();
        if shown_length > length {
            return format!("{shown}...");
        }
        shown.push_str(&next);
    }
    shown
}

/// The text's first `length` characters, with `...` when there were more.
fn cut(text: &str, length: usize) -> String {
    let start: String = text.chars().take(length).collect();
    match start.len() < text.len() {
        true => format!("{start}..."),
        false => start,
    }
}

/// A path for a message: escaped and quoted.
pub fn shown(path: &Path) -> String {
    format!("\"{}\"", escaped(&path.to_string_lossy()))
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHomeDirectory => write!(
                formatter,
                "cannot find the home directory: set HOME, or CTXM_LIBRARY and XDG_CONFIG_HOME"
            ),
            Self::NoDataHome => write!(
                formatter,
                "cannot find the home directory for the registry of projects: set HOME or \
                 XDG_DATA_HOME"
            ),
            Self::NoLibrary { path } => write!(
                formatter,
                "there is no library at {path}; create one with `ctxm library init`"
            ),
            Self::LibraryExists { path } => write!(
                formatter,
                "there is already something at {path}; nothing was changed"
            ),
            Self::OutputClosed => write!(formatter, "the output was closed"),
            Self::OutputNotOpen(run) => formatter.write_str(run.refusal()),
            Self::Failed(message) => formatter.write_str(message),
            Self::NotUnderstood { statement, command } => {
                write!(formatter, "{statement}; see `{} --help`", command.join(" "))
            }
        }
    }
}

impl From<ctxm_library_git::CreateError> for CliError {
    fn from(error: ctxm_library_git::CreateError) -> Self {
        match error {
            ctxm_library_git::CreateError::Occupied { path } => Self::library_exists(&path),
            failed => Self::Failed(failed.to_string()),
        }
    }
}

impl std::error::Error for CliError {}

impl From<ctxm_library_git::OpenError> for CliError {
    fn from(error: ctxm_library_git::OpenError) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<ctxm_core::library::LibraryError> for CliError {
    fn from(error: ctxm_core::library::LibraryError) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<ctxm_core::library::StoreError> for CliError {
    fn from(error: ctxm_core::library::StoreError) -> Self {
        Self::Failed(error.to_string())
    }
}
