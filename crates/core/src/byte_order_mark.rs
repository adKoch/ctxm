//! The UTF-8 byte-order mark: an encoding marker at the start of a file, not content (ADR-014).

use crate::merge::MergeOutcome;

const MARK: &str = "\u{feff}";

/// Runs the 3-way merge of an update on the three texts without their leading marks and puts the
/// file's own mark (`ours`) back in front. A fragment's mark in the base or the new render is no
/// content, so it never conflicts or lands mid-file (ADR-014).
pub(crate) fn merge_unmarked(
    base: &str,
    ours: &str,
    theirs: &str,
    merge: impl FnOnce(&str, &str, &str) -> MergeOutcome,
) -> MergeOutcome {
    let (mark, ours) = split_str(ours);
    let marked = |text: String| format!("{mark}{text}");
    match merge(split_str(base).1, ours, split_str(theirs).1) {
        MergeOutcome::Clean(text) => MergeOutcome::Clean(marked(text)),
        MergeOutcome::Conflicted(text) => MergeOutcome::Conflicted(marked(text)),
    }
}

/// The leading mark (empty when there is none) and the rest of the bytes.
pub(crate) fn split_bytes(bytes: &[u8]) -> (&[u8], &[u8]) {
    bytes.split_at(leading_length(bytes.starts_with(MARK.as_bytes())))
}

/// The leading mark (empty when there is none) and the rest of the text.
pub(crate) fn split_str(text: &str) -> (&str, &str) {
    text.split_at(leading_length(text.starts_with(MARK)))
}

fn leading_length(has_mark: bool) -> usize {
    if has_mark {
        MARK.len()
    } else {
        0
    }
}
