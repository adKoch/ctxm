//! The line merge of the whole file, for an update it cannot write per key (ADR-020 §5). A
//! conflict the per-key merge found stays a conflict whatever the line merge says (ADR-004): the
//! whole-file conflict shared with the TOML update (`merge::conflicted_by_lines`).

use crate::merge::{self, merge_lines, MergeOutcome};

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
    merge::conflicted_by_lines(file.base, file.ours, file.theirs)
}
