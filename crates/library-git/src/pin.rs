//! Finding the commit a library is pinned to. A pin is a commit id, never a name that can move
//! (ADR-005), so branches, tags and revision expressions such as `HEAD~1` are not accepted.

use git2::{ErrorCode, Oid, Repository};

const SHORTEST_ID: usize = 4;
const LONGEST_ID: usize = 40;

/// Why a pin could not be found.
pub(crate) enum PinProblem {
    NotAnId,
    Unknown,
    Ambiguous,
}

/// The commit `HEAD` points to, or `None` in a repository without commits.
pub(crate) fn current(repository: &Repository) -> Option<Oid> {
    let head = repository.head().ok()?;
    head.peel_to_commit().ok().map(|commit| commit.id())
}

/// The commit with this full or abbreviated hexadecimal id.
pub(crate) fn by_id(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    if !looks_like_id(text) {
        return Err(PinProblem::NotAnId);
    }
    let object = find_object(repository, text)?;
    let commit = object.peel_to_commit().map_err(|_| PinProblem::Unknown)?;
    Ok(commit.id())
}

fn looks_like_id(text: &str) -> bool {
    (SHORTEST_ID..=LONGEST_ID).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn find_object<'a>(
    repository: &'a Repository,
    text: &'a str,
) -> Result<git2::Object<'a>, PinProblem> {
    let found = if text.len() == LONGEST_ID {
        Oid::from_str(text).and_then(|id| repository.find_object(id, None))
    } else {
        repository.find_object_by_prefix(text, None)
    };
    found.map_err(|error| match error.code() {
        ErrorCode::Ambiguous => PinProblem::Ambiguous,
        _ => PinProblem::Unknown,
    })
}
