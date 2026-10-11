//! Plain text handler: line or block append and prepend, optionally skipping duplicate lines.

#[cfg(test)]
mod tests;

use std::collections::HashSet;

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
    /// they separate blocks. Repeats inside the fragment itself are kept too: only the file
    /// decides what is a duplicate. Line endings (`\n` or `\r\n`) do not matter for the match.
    pub fn skipping_duplicate_lines() -> Self {
        Self {
            skip_duplicate_lines: true,
        }
    }

    fn fragment_to_add(&self, combination: &Combination) -> Vec<u8> {
        if !self.skip_duplicate_lines {
            return combination.fragment.to_vec();
        }
        let known: HashSet<&[u8]> = combination
            .existing
            .split(|&b| b == b'\n')
            .map(content)
            .collect();
        combination
            .fragment
            .split_inclusive(|&b| b == b'\n')
            .filter(|line| is_blank(line) || !known.contains(content(line)))
            .flatten()
            .copied()
            .collect()
    }
}

impl FormatHandler for TextHandler {
    fn name(&self) -> &'static str {
        "text"
    }

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        let existing = combination.existing;
        Ok(match combination.strategy {
            Some(Strategy::Append) => {
                Combined::changed(join(existing, &self.fragment_to_add(combination)))
            }
            Some(Strategy::Prepend) => {
                Combined::changed(join(&self.fragment_to_add(combination), existing))
            }
            Some(Strategy::Replace) => Combined::changed(combination.fragment.to_vec()),
            Some(Strategy::SkipIfExists) => {
                Combined::unchanged(combination, WarningKind::SkippedExisting)
            }
            None => Combined::unchanged(combination, WarningKind::SkippedWithoutStrategy),
            Some(strategy) => {
                return Err(HandlerError::UnsupportedStrategy {
                    handler: self.name(),
                    strategy,
                })
            }
        })
    }
}

/// The line without its line ending.
fn content(line: &[u8]) -> &[u8] {
    let end = line
        .iter()
        .rposition(|&b| b != b'\n' && b != b'\r')
        .map_or(0, |last| last + 1);
    &line[..end]
}

fn is_blank(line: &[u8]) -> bool {
    line.iter().all(u8::is_ascii_whitespace)
}

/// Joins two blocks, ending the first with a line break only when something follows it.
fn join(first: &[u8], second: &[u8]) -> Vec<u8> {
    let needs_break = !first.is_empty() && !second.is_empty() && !first.ends_with(b"\n");
    let separator: &[u8] = if needs_break { b"\n" } else { b"" };
    [first, separator, second].concat()
}
