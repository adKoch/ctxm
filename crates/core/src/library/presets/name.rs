//! Preset name grammar (`[A-Za-z0-9_-]+`) and ordered preset list validation.
//! Shared by manifest parsing, preset resolution, CLI flags, and server query guards.

use std::collections::HashSet;
use std::fmt;

use super::error::PresetError;

/// Why a preset name is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetNameProblem {
    Empty,
    /// Anything outside `[A-Za-z0-9_-]`: path separators, `..`, spaces, parentheses, commas,
    /// control or invisible characters, or non-ASCII text.
    InvalidCharacter,
}

impl fmt::Display for PresetNameProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Empty => "the preset name is empty",
            Self::InvalidCharacter => "a preset name uses only ASCII letters, digits, `_` and `-`",
        })
    }
}

/// Accepts only `[A-Za-z0-9_-]+`. Every other character is refused, never normalised.
pub fn check_preset_name(name: &str) -> Result<(), PresetNameProblem> {
    if name.is_empty() {
        return Err(PresetNameProblem::Empty);
    }
    let valid =
        |character: char| character.is_ascii_alphanumeric() || matches!(character, '_' | '-');
    match name.chars().all(valid) {
        true => Ok(()),
        false => Err(PresetNameProblem::InvalidCharacter),
    }
}

/// Validates an ordered list of preset names: non-empty, every name matches `[A-Za-z0-9_-]+`,
/// and no preset appears twice (`p1,p1`).
pub fn check_preset_list(names: &[String]) -> Result<(), PresetError> {
    if names.is_empty() {
        return Err(PresetError::EmptyList);
    }
    let mut seen = HashSet::with_capacity(names.len());
    for name in names {
        check_preset_name(name).map_err(|problem| PresetError::InvalidName {
            name: name.clone(),
            problem,
        })?;
        if !seen.insert(name.as_str()) {
            return Err(PresetError::Duplicate { name: name.clone() });
        }
    }
    Ok(())
}

/// Parses a comma-separated preset list (`"p1,p2"`), refusing empty strings, empty items
/// (`"p1,"`, `",p1"`), malformed names, and duplicates (`"p1,p1"`).
pub fn parse_preset_list(raw: &str) -> Result<Vec<String>, PresetError> {
    if raw.is_empty() {
        return Err(PresetError::EmptyList);
    }
    let names: Vec<String> = raw.split(',').map(str::to_string).collect();
    check_preset_list(&names)?;
    Ok(names)
}
