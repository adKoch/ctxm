//! Whole-file handler for binary or unknown types: only `replace` or `skip-if-exists` (ADR-011).
//! Content is bytes, so a binary file is never converted.

#[cfg(test)]
mod tests;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::merge_type::MergeType;

#[derive(Debug, Default)]
pub struct WholeFileHandler;

impl FormatHandler for WholeFileHandler {
    fn name(&self) -> &'static str {
        "whole-file"
    }

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.merge_type {
            Some(MergeType::Replace) => Ok(Combined::changed(combination.fragment.to_vec())),
            Some(MergeType::SkipIfExists) => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedExisting,
            )),
            None => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedWithoutMergeType,
            )),
            Some(other) => Err(HandlerError::unsupported(self.name(), combination, other)),
        }
    }
}
