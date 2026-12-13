//! The one canonical form of the paths and names a template uses: targets, fragment paths, link
//! names and template names (ADR-008, decision 5). Anything else is refused, never normalised, so
//! two spellings can never name the same thing and slip past the override and diamond checks.

use std::fmt;

use super::error::LibraryError;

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
    /// A control character (NUL and newline included) or an invisible one (bidi overrides,
    /// zero-width characters, U+2028/U+2029): it could forge lines or names in a preview.
    ControlCharacter,
    /// A segment ending in a dot or a space, which Windows trims (so `.. ` would become `..`).
    TrailingDotOrSpace,
    /// A `.git` segment in a name the library stores (`check_storable`): git keeps that name for
    /// its own data and never stores a file below it. A target may have one (a code mark).
    GitFolder,
    /// `(`, `)`, or `,` in a name the library stores (`check_storable`): reserved for preset
    /// instance syntax `template(p1,p2)`. Existing templates and locks use `check_relative` and
    /// stay readable.
    ReservedCharacter,
}

impl fmt::Display for PathProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            PathProblem::Empty => "the path is empty",
            PathProblem::Absolute => "the path is absolute",
            PathProblem::LeavesProject => "the path leaves its folder through `..`",
            PathProblem::Backslash => "the path uses `\\`; the separator is `/`",
            PathProblem::NotCanonical => "the path has an empty or `.` segment",
            PathProblem::ControlCharacter => "the path contains a control or invisible character",
            PathProblem::TrailingDotOrSpace => "a path segment ends in a dot or a space",
            PathProblem::GitFolder => "a path segment is `.git`, which git keeps for itself",
            PathProblem::ReservedCharacter => {
                "the name contains `(`, `)`, or `,`, which are reserved for preset syntax"
            }
        })
    }
}

/// `check_relative`, no `.git` segment in any spelling of its case (git refuses `.GIT` too),
/// and no `(`, `)`, or `,` (reserved for preset instance syntax `template(p1,p2)`): for a name
/// the library stores as a folder, such as a new template's.
pub fn check_storable(path: &str) -> Result<(), PathProblem> {
    check_relative(path)?;
    let is_git_folder = |segment: &str| segment.eq_ignore_ascii_case(".git");
    if path.split('/').any(is_git_folder) {
        return Err(PathProblem::GitFolder);
    }
    if path.contains(['(', ')', ',']) {
        return Err(PathProblem::ReservedCharacter);
    }
    Ok(())
}

/// `check_storable` for the name of a template the library is to store: the one name check of
/// composing and authoring, so a composed and an authored template accept the same names.
pub(crate) fn check_template_name(name: &str) -> Result<(), LibraryError> {
    check_storable(name).map_err(|problem| LibraryError::InvalidName {
        name: name.to_string(),
        version: None,
        problem,
    })
}

/// Accepts only a relative, `/`-separated path in canonical form that stays inside the folder it
/// is relative to.
pub fn check_relative(path: &str) -> Result<(), PathProblem> {
    if path.is_empty() {
        return Err(PathProblem::Empty);
    }
    if path.chars().any(is_hidden) {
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
/// template must not be able to forge a line there (ADR-008). The one escaping function of the
/// workspace: the CLI's preview and porcelain output both use it (ADR-014 §4).
pub fn escaped(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for character in text.chars() {
        push_escaped(&mut result, character);
    }
    result
}

/// `escape_debug` covers controls, quotes, backslashes, combining and non-printing characters,
/// and today writes the invisible format characters as `\u{..}` too; the explicit branch keeps
/// that true if a later Unicode table prints one. An apostrophe stays as it is: no field is
/// delimited by it.
fn push_escaped(result: &mut String, character: char) {
    if character == '\'' {
        result.push(character);
    } else if is_hidden(character) && !character.is_control() {
        result.extend(character.escape_unicode());
    } else {
        result.extend(character.escape_debug());
    }
}

/// The text escaped, cut with `...` where it would print more than `length` characters, so an
/// input from outside cannot flood a one-line message (`.claude/rules/network-security.md` 3).
/// The cut counts the escapes (a bidi mark prints as the 8 characters of `\u{202e}`), so a line
/// promised to be at most `length` long is. An escape is kept whole or left out.
pub fn escaped_within(text: &str, length: usize) -> String {
    cut_within(text, length, escaped)
}

/// The start of the text whose escapes print at most `length` characters, shown by `show`, and
/// `...` when the text goes on: every form of one text is cut at the same character.
pub(crate) fn cut_within(text: &str, length: usize, show: fn(&str) -> String) -> String {
    let kept = escaped_start_within(text, length);
    match kept.len() < text.len() {
        true => format!("{}...", show(kept)),
        false => show(kept),
    }
}

fn escaped_start_within(text: &str, length: usize) -> &str {
    let mut shown_length = 0;
    for (at, character) in text.char_indices() {
        shown_length += escaped(character.encode_utf8(&mut [0; 4])).chars().count();
        if shown_length > length {
            return &text[..at];
        }
    }
    text
}

/// Like `escaped`, but keeps line breaks: for a message that has lines of its own, such as a
/// TOML parse error that quotes the offending source line.
pub(crate) fn escaped_keeping_lines(text: &str) -> String {
    let escape = |character: char| match character {
        '\n' => "\n".to_string(),
        hidden if is_hidden(hidden) => hidden.escape_unicode().to_string(),
        shown => shown.to_string(),
    };
    text.chars().map(escape).collect()
}

/// Control characters (Cc) and the invisible or separating Unicode characters (Cf, Zl, Zp), such
/// as a right-to-left override that makes `a<RLO>dm.exe` read as another name. The standard
/// library has no category lookup, so the Cf ranges are listed (Unicode 16).
pub(crate) fn is_hidden(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{AD}'
                | '\u{600}'..='\u{605}'
                | '\u{61C}'
                | '\u{6DD}'
                | '\u{70F}'
                | '\u{890}'..='\u{891}'
                | '\u{8E2}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{110BD}'
                | '\u{110CD}'
                | '\u{13430}'..='\u{1343F}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0001}'
                | '\u{E0020}'..='\u{E007F}'
        )
}

fn has_drive_letter(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
