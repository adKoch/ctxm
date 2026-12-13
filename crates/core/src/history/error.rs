//! Why a history cannot be saved or read. Names that may come from a hand-edited or cloned lock
//! are printed escaped, so they cannot forge lines in a message (ADR-008).

use std::fmt;

use super::pin::PinProblem;
use super::port::ProjectError;
use crate::library::{escaped, PathProblem, PresetError, VariableProblem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    Project(ProjectError),
    /// The lock is not valid TOML or does not follow the format.
    Unreadable(String),
    /// A key the lock holds is read only from the format version that added it.
    NeedsVersion {
        key: &'static str,
        version: u32,
    },
    /// A key the lock held before format version `version` is replaced by `by`, and is not read
    /// beside it, so a file never has two answers.
    KeyReplaced {
        key: &'static str,
        by: &'static str,
        version: u32,
    },
    /// `.ctxm/own.toml`, the applied own layer, is not valid TOML, of another version, or does
    /// not follow the format.
    OwnLayerUnreadable(String),
    UnsupportedVersion(u32),
    /// A project value name a template could not reach, or a reserved one: the rule and the
    /// problem are those of template variables (`library::variables`).
    InvalidValue {
        name: String,
        problem: VariableProblem,
    },
    /// A kept template default (lock format 7) under a name no template variable can have.
    InvalidDefault {
        name: String,
        problem: VariableProblem,
    },
    UnsafePath {
        path: String,
        problem: PathProblem,
    },
    /// A managed file inside `.ctxm/` could overwrite the history.
    InsideHistoryFolder(String),
    UnknownMergeType(String),
    /// A template or file listed twice; `kind` says which.
    Duplicate {
        kind: &'static str,
        name: String,
    },
    /// A managed file that is also the folder of another one.
    FileIsFolder(String),
    UnknownTemplate {
        file: String,
        template: String,
    },
    /// A managed file the lock gives no template (lock format 5 lists them per file).
    NoTemplate(String),
    /// The lock promises a stored copy that is not there (`copy` is `base` or `rendered`).
    MissingCopy {
        copy: &'static str,
        path: String,
    },
    /// A template's source or commit that is empty or has characters a pin never has.
    InvalidField {
        template: String,
        field: &'static str,
        value: String,
    },
    /// A template's pin that reads as no pin: a commit that is no commit id, a version outside
    /// the grammar (lock format 8).
    InvalidPin {
        template: String,
        problem: PinProblem,
    },
    /// A template's preset list in the lock breaks the preset grammar or repeats a preset
    /// (lock format 9).
    InvalidPreset {
        template: String,
        problem: PresetError,
    },
    /// The top-level `ctxm_version` string in the lock is empty or has unusable characters
    /// (lock format 9).
    InvalidCtxmVersion(String),
    /// A save that disagrees with the history it belongs to, or a file entry with itself.
    Inconsistent {
        path: String,
        reason: &'static str,
    },
}

impl From<ProjectError> for HistoryError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl fmt::Display for HistoryError {
    // One match over every variant reads better than splitting it (clean-code, Exceptions).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(error) => error.fmt(formatter),
            Self::Unreadable(message) => write!(formatter, "ctxm.lock is invalid: {message}"),
            Self::NeedsVersion { key, version } => write!(
                formatter,
                "ctxm.lock is invalid: `{key}` needs format version {version}"
            ),
            Self::KeyReplaced { key, by, version } => write!(
                formatter,
                "ctxm.lock is invalid: `{key}` is replaced by `{by}` from format version {version}"
            ),
            Self::OwnLayerUnreadable(message) => {
                write!(formatter, "own.toml is invalid: {message}")
            }
            Self::UnsupportedVersion(found) => write!(
                formatter,
                "ctxm.lock has format version {found}, which this ctxm cannot read"
            ),
            Self::InvalidValue { name, problem } => write!(
                formatter,
                "project value `{}` is refused: {problem}",
                escaped(name)
            ),
            Self::InvalidDefault { name, problem } => write!(
                formatter,
                "template default `{}` in ctxm.lock is refused: {problem}",
                escaped(name)
            ),
            Self::UnsafePath { path, problem } => {
                write!(formatter, "path `{}` is refused: {problem}", escaped(path))
            }
            Self::InsideHistoryFolder(path) => write!(
                formatter,
                "path `{}` is inside .ctxm/, which only ctxm writes",
                escaped(path)
            ),
            Self::UnknownMergeType(name) => {
                write!(formatter, "unknown merge type `{}`", escaped(name))
            }
            Self::Duplicate { kind, name } => {
                write!(formatter, "{kind} `{}` is listed twice", escaped(name))
            }
            Self::FileIsFolder(path) => write!(
                formatter,
                "file `{}` is also the folder of another managed file",
                escaped(path)
            ),
            Self::MissingCopy { copy, path } => write!(
                formatter,
                "the {copy} copy of `{}` is listed in ctxm.lock but missing from .ctxm/",
                escaped(path)
            ),
            Self::UnknownTemplate { file, template } => write!(
                formatter,
                "file `{}` names template `{}`, which is not applied",
                escaped(file),
                escaped(template)
            ),
            Self::NoTemplate(file) => write!(
                formatter,
                "file `{}` names no template it belongs to",
                escaped(file)
            ),
            Self::InvalidField {
                template,
                field,
                value,
            } => write!(
                formatter,
                "template `{}` in ctxm.lock: {field} `{}` is empty or has unusable characters",
                escaped(template),
                escaped(value)
            ),
            Self::InvalidPin { template, problem } => write!(
                formatter,
                "template `{}` in ctxm.lock: {problem}",
                escaped(template)
            ),
            Self::InvalidPreset { template, problem } => write!(
                formatter,
                "template `{}` in ctxm.lock: {problem}",
                escaped(template)
            ),
            Self::InvalidCtxmVersion(value) => write!(
                formatter,
                "ctxm_version `{}` in ctxm.lock is empty or has unusable characters",
                escaped(value)
            ),
            Self::Inconsistent { path, reason } => {
                write!(formatter, "file `{}`: {reason}", escaped(path))
            }
        }
    }
}

impl std::error::Error for HistoryError {}
