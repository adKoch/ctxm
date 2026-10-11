//! Whole-file handler for binary or unknown types: only `replace` or `skip-if-exists` (ADR-006).
//! Content is bytes, so a binary file is never converted.

#[cfg(test)]
mod tests;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::strategy::Strategy;

#[derive(Debug, Default)]
pub struct WholeFileHandler;

impl FormatHandler for WholeFileHandler {
    fn name(&self) -> &'static str {
        "whole-file"
    }

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.strategy {
            Some(Strategy::Replace) => Ok(Combined::changed(combination.fragment.to_vec())),
            Some(Strategy::SkipIfExists) => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedExisting,
            )),
            None => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedWithoutStrategy,
            )),
            Some(strategy) => Err(self.unsupported(strategy)),
        }
    }
}

impl WholeFileHandler {
    fn unsupported(&self, strategy: Strategy) -> HandlerError {
        HandlerError::UnsupportedStrategy {
            handler: self.name(),
            strategy,
        }
    }
}
