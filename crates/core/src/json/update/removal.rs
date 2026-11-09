//! Taking entries out of a container: an entry with the comma and space that set it apart, and in
//! a container whose entries sit on their own lines, its whole lines.

use std::ops::Range;

use crate::json::edits::Edit;
use crate::json::syntax::Node;

/// The edits that take the entries at `removed` (indices, in order) out of `container`. Not
/// every entry is removed: a container left empty is written anew by the caller.
pub(super) fn removals(text: &str, container: &Node, removed: &[usize]) -> Vec<Edit> {
    let entries = container.entry_spans();
    runs(removed)
        .into_iter()
        .map(|run| Edit {
            span: run_span(text, &entries, run),
            text: String::new(),
        })
        .collect()
}

/// Entries removed one after the other go as one, so two removals never share a comma.
fn runs(removed: &[usize]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for &index in removed {
        match runs.last_mut() {
            Some(run) if run.end == index => run.end += 1,
            _ => runs.push(index..index + 1),
        }
    }
    runs
}

/// Up to the next entry, or from the entry before when the run ends the container.
fn run_span(text: &str, entries: &[Range<usize>], run: Range<usize>) -> Range<usize> {
    let first = &entries[run.start];
    match entries.get(run.end) {
        Some(next) if starts_line(text, first.start) && starts_line(text, next.start) => {
            line_start(text, first.start)..line_start(text, next.start)
        }
        Some(next) => first.start..next.start,
        None => entries[run.start - 1].end..entries[run.end - 1].end,
    }
}

/// Whether only spaces or tabs come before `offset` on its line.
pub(super) fn starts_line(text: &str, offset: usize) -> bool {
    text[line_start(text, offset)..offset]
        .bytes()
        .all(|byte| matches!(byte, b' ' | b'\t'))
}

pub(super) fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |at| at + 1)
}
