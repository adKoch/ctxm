//! Template versions (REQ-010 amendment 1): the grammar of a version, the order of a template's
//! releases, and the `<name>@<version>` form of links, arguments and git tags. A version becomes
//! part of a git tag name, so its grammar is a boundary check: a text outside it is refused,
//! never repaired, and one version has one spelling.
//! The page: `wiki/pages/core/library/versions/README.md`.

mod order;
mod problem;
mod reference;

use std::fmt;

pub use order::{ReleaseRank, ReleaseTime};
pub use problem::{VersionError, VersionProblem};
pub(crate) use reference::RefusedName;
pub use reference::TemplateReference;

/// The longest version read. No requirement names a length; 64 characters hold any version an
/// owner writes and keep a refusal's message short. It does not bound the tag's file name, which
/// holds the template's name too.
const MAX_LENGTH: usize = 64;

/// One version of a template as its owner wrote it: `2.0`, `2.1.3`, `2.1-a`.
///
/// It has no order of its own: versions with equal numbers are ordered by when they were
/// released, which only `ReleaseRank` knows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    numbers: Numbers,
    suffix: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Numbers {
    first: u32,
    second: u32,
    /// `None` when only `x.y` was written, so `2.1` and `2.1.0` stay two versions.
    third: Option<u32>,
}

impl Version {
    /// Reads `x.y` or `x.y.z` with an optional `-suffix`. The error names the text, escaped, and
    /// why it is refused.
    pub fn parse(text: &str) -> Result<Self, VersionError> {
        read_version(text).map_err(|problem| VersionError::new(text, problem))
    }

    /// The suffix after the first `-`, as written; none for a plain version.
    pub fn suffix(&self) -> Option<&str> {
        self.suffix.as_deref()
    }

    /// The numbers the order compares: a third number that was not written counts as 0.
    pub fn numbers(&self) -> [u32; 3] {
        let Numbers {
            first,
            second,
            third,
        } = self.numbers;
        [first, second, third.unwrap_or(0)]
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.numbers.first, self.numbers.second)?;
        if let Some(third) = self.numbers.third {
            write!(formatter, ".{third}")?;
        }
        match &self.suffix {
            Some(suffix) => write!(formatter, "-{suffix}"),
            None => Ok(()),
        }
    }
}

fn read_version(text: &str) -> Result<Version, VersionProblem> {
    check_characters(text)?;
    let (numbers, suffix) = match text.split_once('-') {
        Some((numbers, suffix)) => (numbers, Some(suffix)),
        None => (text, None),
    };
    Ok(Version {
        numbers: read_numbers(numbers)?,
        suffix: suffix.map(read_suffix).transpose()?,
    })
}

/// Everything a git tag name refuses or reads specially (`/`, `\`, `@`, `~ ^ : ? * [`, spaces,
/// control characters) is outside the allowed set, and so are letters and digits of other
/// scripts, which could pass for an ASCII version.
fn check_characters(text: &str) -> Result<(), VersionProblem> {
    if text.is_empty() {
        return Err(VersionProblem::Empty);
    }
    if !text.chars().all(is_version_character) {
        return Err(VersionProblem::ForbiddenCharacter);
    }
    if text.len() > MAX_LENGTH {
        return Err(VersionProblem::TooLong);
    }
    Ok(())
}

fn is_version_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '-')
}

fn read_numbers(text: &str) -> Result<Numbers, VersionProblem> {
    let mut parts = text.split('.');
    let written = (parts.next(), parts.next(), parts.next(), parts.next());
    let (Some(first), Some(second), third, None) = written else {
        return Err(VersionProblem::NotNumbers);
    };
    Ok(Numbers {
        first: read_number(first)?,
        second: read_number(second)?,
        third: third.map(read_number).transpose()?,
    })
}

/// A leading zero is refused, not dropped: `2.01` and `2.1` would be two tags for one version.
fn read_number(text: &str) -> Result<u32, VersionProblem> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(VersionProblem::NotNumbers);
    }
    if text.len() > 1 && text.starts_with('0') {
        return Err(VersionProblem::LeadingZero);
    }
    text.parse().map_err(|_| VersionProblem::NumberTooLarge)
}

/// The suffix is parts joined by dots, none empty: git refuses a tag name with `..` or a
/// closing dot, and Windows trims the dot.
fn read_suffix(text: &str) -> Result<String, VersionProblem> {
    if text.is_empty() {
        return Err(VersionProblem::EmptySuffix);
    }
    if text.split('.').any(str::is_empty) {
        return Err(VersionProblem::EmptySuffixPart);
    }
    if ends_like_a_lock_file(text) {
        return Err(VersionProblem::LockEnding);
    }
    Ok(text.to_string())
}

/// While git writes a tag it keeps `<tag>.lock` beside it, and it refuses a tag named so. Any
/// case counts: a filesystem that ignores case takes `.LOCK` for the same file.
fn ends_like_a_lock_file(suffix: &str) -> bool {
    suffix.to_ascii_lowercase().ends_with(".lock")
}
