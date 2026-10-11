//! Safe relative paths: targets, fragment paths and template names (ADR-008, decision 5).

use std::fmt;

/// Why a path is refused. Symlink escapes need the filesystem and are checked by the adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathProblem {
    Empty,
    Absolute,
    LeavesProject,
}

impl fmt::Display for PathProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            PathProblem::Empty => "the path is empty",
            PathProblem::Absolute => "the path is absolute",
            PathProblem::LeavesProject => "the path leaves its folder through `..`",
        })
    }
}

/// Accepts only a relative path that stays inside the folder it is relative to.
pub fn check_relative(path: &str) -> Result<(), PathProblem> {
    if path.is_empty() {
        return Err(PathProblem::Empty);
    }
    if is_absolute(path) {
        return Err(PathProblem::Absolute);
    }
    if path.split(['/', '\\']).any(|part| part == "..") {
        return Err(PathProblem::LeavesProject);
    }
    Ok(())
}

fn is_absolute(path: &str) -> bool {
    path.starts_with(['/', '\\']) || has_drive_letter(path)
}

fn has_drive_letter(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
