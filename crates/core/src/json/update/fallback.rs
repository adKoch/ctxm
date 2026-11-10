//! The line merge of the whole file, for an update it cannot write per key (ADR-020 §5). `diffy`
//! can merge a rewritten block clean and drop a side's deletion (`handler-pitfalls.md`), so a
//! conflict the per-key merge found stays a conflict whatever the line merge says (ADR-004).

use crate::line_ending::LineEnding;
use crate::merge::{line_ending_of, merge_lines, MergeOutcome};

/// The three texts of the file: the base (last render), ours (the file) and theirs (new render).
pub(super) struct WholeFile<'a> {
    pub base: &'a str,
    pub ours: &'a str,
    pub theirs: &'a str,
}

/// The per-key merge found no conflict: the line merge decides.
pub(super) fn merged_by_lines(file: &WholeFile) -> MergeOutcome {
    merge_lines(file.base, file.ours, file.theirs)
}

/// The per-key merge found a conflict it could not mark: a clean line merge would hide it, so the
/// whole file is then one conflict.
pub(super) fn conflicted_by_lines(file: &WholeFile) -> MergeOutcome {
    match merged_by_lines(file) {
        MergeOutcome::Clean(_) => MergeOutcome::Conflicted(whole_file_conflict(file)),
        conflicted => conflicted,
    }
}

/// Markers around the three whole texts, each marker on its own line in the file's line ending
/// (`line-merge/conflict-markers.md`); ours stays byte for byte, a side without a final line
/// break gets one before the marker after it.
fn whole_file_conflict(file: &WholeFile) -> String {
    let line_ending = line_ending_of(file.ours);
    let eol = line_ending.as_str();
    let mut text = format!("<<<<<<< ours{eol}");
    let sections = [
        (file.ours, "||||||| original"),
        (file.base, "======="),
        (file.theirs, ">>>>>>> theirs"),
    ];
    for (side, marker) in sections {
        text.push_str(side);
        text.push_str(break_before_marker(side, line_ending));
        text.push_str(marker);
        text.push_str(eol);
    }
    text
}

fn break_before_marker(side: &str, line_ending: LineEnding) -> &'static str {
    match side.is_empty() || side.ends_with('\n') {
        true => "",
        false => line_ending.break_after(side.as_bytes()),
    }
}
