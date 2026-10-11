//! The one canonical form of the paths and names a template uses: targets, fragment paths, link
//! names and template names (ADR-008, decision 5). Anything else is refused, never normalised, so
//! two spellings can never name the same thing and slip past the override and diamond checks.

use std::fmt;

/// Why a path is refused. Symlink escapes need the filesystem and are checked by the adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathProblem {
    Empty,
    Absolute,
    LeavesProject,
    /// A `\`: the separator is `/` only, so one path has one spelling on every platform.
    Backslash,
    /// An empty or `.` segment: `a//b`, `a/./b`, `a/`, `.`.
    NotCanonical,
    /// A control character, NUL and newline included: it could forge lines in a preview.
    ControlCharacter,
    /// A segment ending in a dot or a space, which Windows trims (so `.. ` would become `..`).
    TrailingDotOrSpace,
}

impl fmt::Display for PathProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            PathProblem::Empty => "the path is empty",
            PathProblem::Absolute => "the path is absolute",
            PathProblem::LeavesProject => "the path leaves its folder through `..`",
            PathProblem::Backslash => "the path uses `\\`; the separator is `/`",
            PathProblem::NotCanonical => "the path has an empty or `.` segment",
            PathProblem::ControlCharacter => "the path contains a control character",
            PathProblem::TrailingDotOrSpace => "a path segment ends in a dot or a space",
        })
    }
}

/// Accepts only a relative, `/`-separated path in canonical form that stays inside the folder it
/// is relative to.
pub fn check_relative(path: &str) -> Result<(), PathProblem> {
    if path.is_empty() {
        return Err(PathProblem::Empty);
    }
    if path.chars().any(char::is_control) {
        return Err(PathProblem::ControlCharacter);
    }
    if path.contains('\\') {
        return Err(PathProblem::Backslash);
    }
    if path.starts_with('/') || has_drive_letter(path) {
        return Err(PathProblem::Absolute);
    }
    path.split('/').try_for_each(check_segment)
}

fn check_segment(segment: &str) -> Result<(), PathProblem> {
    match segment {
        "" | "." => Err(PathProblem::NotCanonical),
        ".." => Err(PathProblem::LeavesProject),
        _ if segment.ends_with(['.', ' ']) => Err(PathProblem::TrailingDotOrSpace),
        _ => Ok(()),
    }
}

/// The text with control characters and quotes escaped, for errors and previews: a name from a
/// template must not be able to forge a line there (ADR-008).
pub(crate) fn escaped(text: &str) -> String {
    let quoted = format!("{text:?}");
    quoted[1..quoted.len() - 1].to_string()
}

fn has_drive_letter(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
