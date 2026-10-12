//! The records of `update --all`: which project each group of records belongs to, the git
//! warning, and how each project ended.

use super::record;

/// `project <path>`: the records up to the next `project` or `outcome` are this project's.
pub fn project(path: &str) -> String {
    record("project", &[path])
}

/// `working-tree <path> uncommitted`: printed after the project's review, before its question,
/// when its git working tree has changes not committed yet.
pub fn uncommitted(path: &str) -> String {
    record("working-tree", &[path, "uncommitted"])
}

/// `working-tree <path> unknown`: in place of `uncommitted` when git cannot tell.
pub fn unknown_working_tree(path: &str) -> String {
    record("working-tree", &[path, "unknown"])
}

/// `outcome <path> <word>`: how the project's update ended, in the summary.
pub fn outcome(path: &str, word: &str) -> String {
    record("outcome", &[path, word])
}
