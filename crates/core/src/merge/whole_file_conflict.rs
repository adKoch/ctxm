//! The whole-file conflict shared by the per-key updates (JSON, TOML). A per-key merge that found
//! a conflict it could not mark merges the whole file by lines; `diffy` can merge that clean and
//! drop a side's deletion (`handler-pitfalls.md`), so a conflict found per key stays a conflict
//! whatever the line merge says (ADR-004).

use super::{line_ending_of, merge_lines, MergeOutcome};
use crate::line_ending::LineEnding;

/// A clean line merge becomes one conflict around the three whole texts; a conflicted line merge
/// is kept as it is.
pub(crate) fn conflicted_by_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    match merge_lines(base, ours, theirs) {
        MergeOutcome::Clean(_) => MergeOutcome::Conflicted(whole_file_conflict(base, ours, theirs)),
        conflicted => conflicted,
    }
}

/// Markers around the three whole texts, each marker on its own line in the file's line ending
/// (`line-merge/conflict-markers.md`); ours stays byte for byte, a side without a final line
/// break gets one before the marker after it.
fn whole_file_conflict(base: &str, ours: &str, theirs: &str) -> String {
    let line_ending = line_ending_of(ours);
    let eol = line_ending.as_str();
    let mut text = format!("<<<<<<< ours{eol}");
    let sections = [
        (ours, "||||||| original"),
        (base, "======="),
        (theirs, ">>>>>>> theirs"),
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
