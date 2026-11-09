//! The format-handler interface (ADR-006): the core's main extension point.
//!
//! A handler decides how a fragment lands in an existing file and what the unit of a 3-way merge
//! is. Plain text merges lines; Markdown merges sections and TOML keys by overriding `merge`.

use std::fmt;

use crate::byte_order_mark;
use crate::merge::{merge_lines, MergeOutcome};
use crate::merge_type::MergeType;

/// One fragment going into one target file. Content is bytes so a binary file survives untouched.
/// `merge_type` is `None` when the template sets none. `existing` is the file already there: the
/// caller writes the fragment itself when the target does not exist, as no merge type applies.
pub struct Combination<'a> {
    pub target: &'a str,
    pub existing: &'a [u8],
    pub fragment: &'a [u8],
    pub merge_type: Option<MergeType>,
}

/// The new file content and what the user must be told about it.
#[derive(Debug, PartialEq)]
pub struct Combined {
    pub content: Vec<u8>,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WarningKind {
    /// `skip-if-exists` met an existing file.
    SkippedExisting,
    /// No merge type was set and the type has no default (ADR-003).
    SkippedWithoutMergeType,
    /// The handler could not read one input, so the file is left as it was: a merge type is never
    /// quietly replaced by another (ADR-011).
    Unreadable {
        source: ContentSource,
        problem: ContentProblem,
    },
}

/// Which input of a combination could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSource {
    Existing,
    Fragment,
}

/// Why an input could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentProblem {
    /// The content does not parse as TOML.
    InvalidToml,
    /// The content is not one valid JSON value (ADR-020 §4).
    InvalidJson,
    /// The content is not valid UTF-8, so it has no text to merge.
    NotUtf8Text,
}

impl fmt::Display for WarningKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkippedExisting => formatter.write_str("already exists, left unchanged"),
            Self::SkippedWithoutMergeType => {
                formatter.write_str("exists and no merge type is set, left unchanged")
            }
            Self::Unreadable { source, problem } => {
                write!(formatter, "{source} {problem}, left unchanged")
            }
        }
    }
}

impl fmt::Display for ContentSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Existing => "the existing file",
            Self::Fragment => "the fragment",
        })
    }
}

impl fmt::Display for ContentProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidToml => "is invalid TOML",
            Self::InvalidJson => "is invalid JSON",
            Self::NotUtf8Text => "cannot be read as text (it is not valid UTF-8)",
        })
    }
}

/// A warning names the target it is about.
#[derive(Debug, PartialEq, Eq)]
pub struct Warning {
    pub target: String,
    pub kind: WarningKind,
}

impl fmt::Display for Warning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.target, self.kind)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum HandlerError {
    /// The handler does not offer the merge type (ADR-011); nothing was produced.
    UnsupportedMergeType {
        target: String,
        handler: &'static str,
        merge_type: MergeType,
    },
}

impl HandlerError {
    pub(crate) fn unsupported(
        handler: &'static str,
        combination: &Combination,
        merge_type: MergeType,
    ) -> Self {
        Self::UnsupportedMergeType {
            target: combination.target.to_string(),
            handler,
            merge_type,
        }
    }
}

impl fmt::Display for HandlerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::UnsupportedMergeType {
            target,
            handler,
            merge_type,
        } = self;
        write!(
            formatter,
            "{target}: the {handler} handler does not support the merge type `{merge_type}`"
        )
    }
}

impl std::error::Error for HandlerError {}

impl Combined {
    pub(crate) fn changed(content: Vec<u8>) -> Self {
        Self {
            content,
            warnings: Vec::new(),
        }
    }

    /// Leaves the existing file as it is and says which input could not be read.
    pub(crate) fn unreadable(
        combination: &Combination,
        source: ContentSource,
        problem: ContentProblem,
    ) -> Self {
        Self::unchanged(combination, WarningKind::Unreadable { source, problem })
    }

    /// Leaves the existing file as it is and says so; nothing is overwritten silently (ADR-003).
    pub(crate) fn unchanged(combination: &Combination, kind: WarningKind) -> Self {
        let warning = Warning {
            target: combination.target.to_string(),
            kind,
        };
        Self {
            content: combination.existing.to_vec(),
            warnings: vec![warning],
        }
    }
}

pub trait FormatHandler {
    fn name(&self) -> &'static str;

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError>;

    /// Refused when the handler lacks `merge_type` (ADR-011). Only `combine` knows, so it combines
    /// `fragment` with an empty file and drops the result: one rule for an apply and a save.
    fn check_merge_type(
        &self,
        target: &str,
        fragment: &[u8],
        merge_type: MergeType,
    ) -> Result<(), HandlerError> {
        let combination = Combination {
            target,
            existing: &[],
            fragment,
            merge_type: Some(merge_type),
        };
        self.combine(&combination).map(|_| ())
    }

    /// 3-way merge of an update: `base` is the previous render, `ours` the current file, `theirs`
    /// the new render. The default merges lines; a format overrides it to merge its own unit. No
    /// leading byte-order mark takes part in the merge; the file's own one stays first (ADR-014).
    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        byte_order_mark::merge_unmarked(base, ours, theirs, merge_lines)
    }
}
