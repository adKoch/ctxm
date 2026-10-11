//! The format-handler interface (ADR-006): the core's main extension point.
//!
//! A handler decides how a fragment lands in an existing file and what the unit of a 3-way merge
//! is. Plain text merges lines; Markdown will merge sections and TOML keys by overriding `merge`.

use std::fmt;

use crate::merge::{merge_lines, MergeOutcome};
use crate::strategy::Strategy;

/// One fragment going into one target file. `strategy` is `None` when the template sets none.
pub struct Combination<'a> {
    pub target: &'a str,
    pub existing: &'a str,
    pub fragment: &'a str,
    pub strategy: Option<Strategy>,
}

/// The new file content and what the user must be told about it.
#[derive(Debug, PartialEq)]
pub struct Combined {
    pub content: String,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WarningKind {
    /// `skip-if-exists` met an existing file.
    SkippedExisting,
    /// No strategy was set and the type has no default (ADR-003).
    SkippedWithoutStrategy,
}

/// A warning names the target it is about.
#[derive(Debug, PartialEq, Eq)]
pub struct Warning {
    pub target: String,
    pub kind: WarningKind,
}

impl fmt::Display for Warning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self.kind {
            WarningKind::SkippedExisting => "already exists, left unchanged",
            WarningKind::SkippedWithoutStrategy => "exists and no strategy is set, left unchanged",
        };
        write!(formatter, "{}: {reason}", self.target)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum HandlerError {
    UnsupportedStrategy {
        handler: &'static str,
        strategy: Strategy,
    },
}

impl fmt::Display for HandlerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::UnsupportedStrategy { handler, strategy } = self;
        write!(
            formatter,
            "the {handler} handler does not support `{strategy}`"
        )
    }
}

impl std::error::Error for HandlerError {}

impl Combined {
    pub(crate) fn changed(content: String) -> Self {
        Self {
            content,
            warnings: Vec::new(),
        }
    }

    /// Leaves the existing file as it is and says so; nothing is overwritten silently (ADR-003).
    pub(crate) fn unchanged(combination: &Combination, kind: WarningKind) -> Self {
        let warning = Warning {
            target: combination.target.to_string(),
            kind,
        };
        Self {
            content: combination.existing.to_string(),
            warnings: vec![warning],
        }
    }
}

pub trait FormatHandler {
    fn name(&self) -> &'static str;

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError>;

    /// 3-way merge of an update: `base` is the previous render, `ours` the current file, `theirs`
    /// the new render. The default merges lines; a format overrides it to merge its own unit.
    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        merge_lines(base, ours, theirs)
    }
}
