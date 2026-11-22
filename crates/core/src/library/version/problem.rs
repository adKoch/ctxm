//! Why a text is not a version. The text comes from outside (a command line, a link, the lock,
//! a git tag), so the message prints it escaped and never longer than a version may be.

use std::fmt;

use super::MAX_LENGTH;
use crate::library::paths::escaped;

/// Why a version is refused. Each sentence says what a version must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionProblem {
    Empty,
    /// Longer than a version may be (`MAX_LENGTH`).
    TooLong,
    /// Anything but ASCII letters, ASCII digits, `.` and `-`: a path separator, `@`, a space, a
    /// control character, what git reads specially in a tag name, a digit of another script.
    ForbiddenCharacter,
    /// Not two or three numbers before the suffix: `2`, `2.0.0.0`, `.`, `..`, `-a`, `2.x`.
    NotNumbers,
    /// `2.01`: a second spelling of `2.1`.
    LeadingZero,
    /// A number above `u32::MAX`, which would wrap around and order as a small one.
    NumberTooLarge,
    /// `2.0-`.
    EmptySuffix,
    /// `2.0-a..b`, `2.0-.a`, `2.0-a.`.
    EmptySuffixPart,
    /// `2.0-x.lock`: git refuses a tag named like the lock file of another one.
    LockEnding,
}

impl fmt::Display for VersionProblem {
    // One match over every variant reads better than splitting it (clean-code rule 22).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the version is empty; write `x.y` or `x.y.z`"),
            Self::TooLong => write!(formatter, "a version has at most {MAX_LENGTH} characters"),
            Self::ForbiddenCharacter => {
                formatter.write_str("a version holds only ASCII letters, digits, `.` and `-`")
            }
            Self::NotNumbers => formatter.write_str(
                "a version is two or three numbers, `x.y` or `x.y.z`, then an optional `-suffix`",
            ),
            Self::LeadingZero => {
                formatter.write_str("a number of a version has no leading zero: `2.1`, not `2.01`")
            }
            Self::NumberTooLarge => {
                write!(formatter, "a number of a version is at most {}", u32::MAX)
            }
            Self::EmptySuffix => formatter.write_str("the suffix after `-` is empty"),
            Self::EmptySuffixPart => {
                formatter.write_str("the suffix has an empty part before, between or after dots")
            }
            Self::LockEnding => {
                formatter.write_str("a version does not end in `.lock`, which git keeps for itself")
            }
        }
    }
}

/// A text refused as a version, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionError {
    version: String,
    problem: VersionProblem,
}

impl VersionError {
    pub(super) fn new(version: &str, problem: VersionProblem) -> Self {
        Self {
            version: version.to_string(),
            problem,
        }
    }

    /// The reason alone, for a caller that maps it to a fixed word.
    pub fn problem(&self) -> VersionProblem {
        self.problem
    }
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let version = shown(&self.version);
        write!(
            formatter,
            "version `{version}` is refused: {}",
            self.problem
        )
    }
}

impl std::error::Error for VersionError {}

/// The text escaped, cut at the longest version so a huge argument cannot flood the message.
fn shown(version: &str) -> String {
    let start: String = version.chars().take(MAX_LENGTH).collect();
    match start.len() < version.len() {
        true => format!("{}...", escaped(&start)),
        false => escaped(&start),
    }
}
