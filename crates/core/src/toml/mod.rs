//! TOML handler: tables and keys are the unit of merge, comments and layout stay (ADR-006).
//! `toml_edit` parses and writes the files, so what the fragment does not touch is kept as it was.

mod combine;
mod conflict;
mod items;
mod line_ending;
mod three_way;

#[cfg(test)]
mod tests;

use toml_edit::DocumentMut;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::merge::{merge_lines, MergeOutcome};
use crate::strategy::Strategy;
use combine::{add_missing, Clash};
use line_ending::restore;

#[derive(Debug)]
pub struct TomlHandler {
    clash: Clash,
}

impl Default for TomlHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl TomlHandler {
    /// `key-merge` adds the fragment's missing keys and leaves the file's own values alone.
    pub fn new() -> Self {
        Self {
            clash: Clash::KeepExisting,
        }
    }

    /// `key-merge` where a key in both takes the fragment's value (a fragment marked to override).
    pub fn overriding() -> Self {
        Self {
            clash: Clash::UseFragment,
        }
    }

    fn key_merge(&self, combination: &Combination) -> Combined {
        match self.merged_content(combination) {
            Some(content) => Combined::changed(content),
            None => Combined::unchanged(combination, WarningKind::SkippedExisting),
        }
    }

    /// `None` when the file or the fragment is not valid TOML: the file is then left as it is.
    fn merged_content(&self, combination: &Combination) -> Option<Vec<u8>> {
        let mut existing = parse(combination.existing)?;
        let fragment = parse(combination.fragment)?;
        add_missing(existing.as_table_mut(), fragment.as_table(), self.clash);
        let original = std::str::from_utf8(combination.existing).ok()?;
        Some(restore(original, existing.to_string()).into_bytes())
    }

    fn unsupported(&self, strategy: Strategy) -> HandlerError {
        HandlerError::UnsupportedStrategy {
            handler: self.name(),
            strategy,
        }
    }
}

fn parse(bytes: &[u8]) -> Option<DocumentMut> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

impl FormatHandler for TomlHandler {
    fn name(&self) -> &'static str {
        "toml"
    }

    /// With no strategy set, an existing TOML target is key-merged (ADR-003).
    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        match combination.strategy {
            None | Some(Strategy::KeyMerge) => Ok(self.key_merge(combination)),
            Some(Strategy::Replace) => Ok(Combined::changed(combination.fragment.to_vec())),
            Some(Strategy::SkipIfExists) => Ok(Combined::unchanged(
                combination,
                WarningKind::SkippedExisting,
            )),
            Some(strategy) => Err(self.unsupported(strategy)),
        }
    }

    fn merge(&self, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
        three_way::merge(base, ours, theirs).unwrap_or_else(|| merge_lines(base, ours, theirs))
    }
}
