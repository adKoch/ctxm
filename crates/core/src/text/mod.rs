//! Plain text handler: line or block append, prepend and append-unique (ADR-011).

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use crate::byte_order_mark;
use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::line_ending::LineEnding;
use crate::merge_type::MergeType;

#[derive(Debug, Default)]
pub struct TextHandler;

impl TextHandler {
    pub fn new() -> Self {
        Self
    }
}

impl FormatHandler for TextHandler {
    fn name(&self) -> &'static str {
        "text"
    }

    fn combine(&self, combination: &Combination) -> Result<Combined, HandlerError> {
        let existing = combination.existing;
        let fragment = combination.fragment;
        Ok(match combination.merge_type {
            Some(MergeType::Append) => Combined::changed(append(existing, fragment)),
            Some(MergeType::Prepend) => Combined::changed(prepend(existing, fragment)),
            Some(MergeType::AppendUnique) => Combined::changed(append_unique(existing, fragment)),
            Some(MergeType::Replace) => Combined::changed(fragment.to_vec()),
            Some(MergeType::SkipIfExists) => {
                Combined::unchanged(combination, WarningKind::SkippedExisting)
            }
            Some(other) => return Err(HandlerError::unsupported(self.name(), combination, other)),
            None => Combined::unchanged(combination, WarningKind::SkippedWithoutMergeType),
        })
    }
}

/// The fragment's own byte-order mark is dropped by the three merges below (ADR-014).
fn append(existing: &[u8], fragment: &[u8]) -> Vec<u8> {
    let (_, fragment) = byte_order_mark::split_bytes(fragment);
    let ending = LineEnding::of_file_or_fragment(existing, fragment);
    join(existing, &ending.apply_to_bytes(fragment), ending)
}

/// The file's own mark stays first, so the fragment goes in after it.
fn prepend(existing: &[u8], fragment: &[u8]) -> Vec<u8> {
    let (_, fragment) = byte_order_mark::split_bytes(fragment);
    let (mark, content) = byte_order_mark::split_bytes(existing);
    let ending = LineEnding::of_file_or_fragment(existing, fragment);
    [
        mark,
        &join(&ending.apply_to_bytes(fragment), content, ending),
    ]
    .concat()
}

fn append_unique(existing: &[u8], fragment: &[u8]) -> Vec<u8> {
    let (_, fragment) = byte_order_mark::split_bytes(fragment);
    let (_, known_content) = byte_order_mark::split_bytes(existing);
    let ending = LineEnding::of_file_or_fragment(existing, fragment);
    let lacking = lines_the_file_lacks(known_content, &ending.apply_to_bytes(fragment));
    join(existing, &lacking, ending)
}

/// The fragment's lines the file does not have yet. Blank lines are always kept, as they separate
/// blocks. Repeats inside the fragment itself are kept too: only the file decides what is a
/// duplicate. Line endings (`\n` or `\r\n`) do not matter for the match.
fn lines_the_file_lacks(existing: &[u8], fragment: &[u8]) -> Vec<u8> {
    let known: HashSet<&[u8]> = existing.split(|&b| b == b'\n').map(content).collect();
    fragment
        .split_inclusive(|&b| b == b'\n')
        .filter(|line| is_blank(line) || !known.contains(content(line)))
        .flatten()
        .copied()
        .collect()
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

/// Joins two blocks, ending the first with a line break only when something follows it. A block
/// holding only a byte-order mark is empty in substance (ADR-014).
fn join(first: &[u8], second: &[u8], ending: LineEnding) -> Vec<u8> {
    let has_content = |block: &[u8]| !byte_order_mark::split_bytes(block).1.is_empty();
    let needs_break = has_content(first) && !second.is_empty() && !first.ends_with(b"\n");
    let separator: &[u8] = if needs_break {
        ending.break_after(first).as_bytes()
    } else {
        b""
    };
    [first, separator, second].concat()
}
