//! Plain text handler: line or block append and prepend, optionally skipping duplicate lines.

#[cfg(test)]
mod tests;

use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::strategy::Strategy;

#[derive(Debug, Default)]
pub struct TextHandler {
    skip_duplicate_lines: bool,
}

impl TextHandler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fragment lines already in the file are not added again. Blank lines are always kept, as
    /// they separate blocks.
    pub fn skipping_duplicate_lines() -> Self {
        Self {
            skip_duplicate_lines: true,
        }
    }

    fn fragment_to_add(&self, combination: &Combination) -> String {
        if !self.skip_duplicate_lines {
            return combination.fragment.to_string();
        }
        let existing: Vec<&str> = combination.existing.lines().collect();
        combination
            .fragment
            .split_inclusive('\n')
            .filter(|line| is_blank(line) || !existing.contains(&line.trim_end_matches('\n')))
            .collect()
    }
}

impl FormatHandler for TextHandler {
    fn name(&self) -> &'static str {
        "text"
    }

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        let added = self.fragment_to_add(combination);
        let existing = combination.existing;
        Ok(match combination.strategy {
            Some(Strategy::Append) => Combined::changed(join(existing, &added)),
            Some(Strategy::Prepend) => Combined::changed(join(&added, existing)),
            Some(Strategy::Replace) => Combined::changed(combination.fragment.to_string()),
            Some(Strategy::SkipIfExists) => {
                Combined::unchanged(combination, WarningKind::SkippedExisting)
            }
            None => Combined::unchanged(combination, WarningKind::SkippedWithoutStrategy),
        })
    }
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// Joins two blocks, ending the first with a line break only when something follows it.
fn join(first: &str, second: &str) -> String {
    if first.is_empty() || second.is_empty() || first.ends_with('\n') {
        return format!("{first}{second}");
    }
    format!("{first}\n{second}")
}
