//! Why a draft cannot be stored or read. A committed draft is input from outside (a cloned
//! project), so every name in a message is printed escaped (ADR-008).

use std::fmt;

use crate::history::{AmbiguousInstance, PinProblem, ProjectError};
use crate::library::{escaped, PathProblem, PresetError, VariableProblem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftError {
    Project(ProjectError),
    /// `draft.toml` is not valid TOML or does not follow the format.
    Unreadable(String),
    /// A key the draft holds is read only from the format version that added it.
    NeedsVersion {
        key: &'static str,
        version: u32,
    },
    /// A key from an older format version is replaced by `by` from format version `version`.
    KeyReplaced {
        key: &'static str,
        by: &'static str,
        version: u32,
    },
    UnsupportedVersion(u32),
    InvalidTemplate {
        name: String,
        problem: PathProblem,
    },
    DuplicateTemplate(String),
    /// A template added to a draft that lists it already.
    AlreadyListed(String),
    /// A template taken out of a draft that does not list it.
    NotListed(String),
    /// A pin names a template the draft does not list.
    PinWithoutTemplate(String),
    /// A template's pin is outside the rules a lock's pin is held to (`PinProblem`).
    InvalidPin {
        template: String,
        problem: PinProblem,
    },
    /// A drafted instance's preset list breaks the preset grammar or repeats a preset.
    InvalidPreset {
        template: String,
        problem: PresetError,
    },
    /// A bare template name matched no plain instance while preset instances exist.
    Ambiguous(AmbiguousInstance),
    /// A commit that is empty or has characters a commit id never has.
    InvalidCommit(String),
    /// A value name a template could not reach, or a reserved one (`library::variables`).
    InvalidValue {
        name: String,
        problem: VariableProblem,
    },
    /// A value given with one apply (`Draft::with_given_values`) under such a name: the draft
    /// does not hold it, so the caller names where it was given.
    InvalidGivenValue {
        name: String,
        problem: VariableProblem,
    },
    UnsafeTarget {
        target: String,
        problem: PathProblem,
    },
    /// A target inside `.ctxm/` could overwrite the history.
    TargetInsideHistoryFolder(String),
    /// Two own fragments name one file (case ignored, as on macOS and Windows).
    DuplicateTarget(String),
    /// An own fragment's target is the folder of another one's.
    TargetIsFolder(String),
    UnknownMergeType {
        target: String,
        merge_type: String,
    },
    /// `draft.toml` lists an own fragment whose content is not stored.
    MissingContent(String),
}

impl From<ProjectError> for DraftError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl fmt::Display for DraftError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(error) => error.fmt(formatter),
            Self::Unreadable(message) => write!(formatter, "draft.toml is invalid: {message}"),
            Self::NeedsVersion { key, version } => write!(
                formatter,
                "draft.toml is invalid: `{key}` needs format version {version}"
            ),
            Self::KeyReplaced { key, by, version } => write!(
                formatter,
                "draft.toml is invalid: `{key}` is replaced by `{by}` from format version {version}"
            ),
            Self::UnsupportedVersion(found) => write!(
                formatter,
                "draft.toml has format version {found}, which this ctxm cannot read"
            ),
            Self::InvalidTemplate { name, problem } => write!(
                formatter,
                "draft template `{}` is refused: {problem}",
                escaped(name)
            ),
            Self::PinWithoutTemplate(name) => write!(
                formatter,
                "draft pins template `{}`, which the draft does not list",
                escaped(name)
            ),
            Self::InvalidPin { template, problem } => write!(
                formatter,
                "draft template `{}` has a pin that is refused: {problem}",
                escaped(template)
            ),
            Self::InvalidPreset { template, problem } => write!(
                formatter,
                "draft template `{}` has presets that are refused: {problem}",
                escaped(template)
            ),
            Self::Ambiguous(error) => error.fmt(formatter),
            Self::DuplicateTemplate(name) => write!(
                formatter,
                "draft template `{}` is listed twice",
                escaped(name)
            ),
            Self::AlreadyListed(name) => write!(
                formatter,
                "template `{}` is already in the draft",
                escaped(name)
            ),
            Self::NotListed(name) => write!(
                formatter,
                "template `{}` is not in the draft",
                escaped(name)
            ),
            Self::InvalidCommit(commit) => write!(
                formatter,
                "draft commit `{}` is empty or has unusable characters",
                escaped(commit)
            ),
            Self::InvalidValue { name, problem } => write!(
                formatter,
                "draft value `{}` is refused: {problem}",
                escaped(name)
            ),
            Self::InvalidGivenValue { name, problem } => write!(
                formatter,
                "the value given for `{}` is refused: {problem}",
                escaped(name)
            ),
            Self::UnsafeTarget { target, problem } => write!(
                formatter,
                "own fragment target `{}` is refused: {problem}",
                escaped(target)
            ),
            Self::TargetInsideHistoryFolder(target) => write!(
                formatter,
                "own fragment target `{}` is inside .ctxm/, which only ctxm writes",
                escaped(target)
            ),
            Self::DuplicateTarget(target) => write!(
                formatter,
                "own fragment target `{}` is listed twice",
                escaped(target)
            ),
            Self::TargetIsFolder(target) => write!(
                formatter,
                "own fragment target `{}` is also the folder of another one",
                escaped(target)
            ),
            Self::UnknownMergeType { target, merge_type } => write!(
                formatter,
                "own fragment `{}` has unknown merge type `{}`",
                escaped(target),
                escaped(merge_type)
            ),
            Self::MissingContent(target) => write!(
                formatter,
                "own fragment `{}` is listed in draft.toml but its content is missing from .ctxm/",
                escaped(target)
            ),
        }
    }
}

impl std::error::Error for DraftError {}
