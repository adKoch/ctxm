//! Finding a commit by its id. A pin is a commit id, never a name that can move (ADR-005), so
//! branches, tags and revision expressions such as `HEAD~1` are not accepted, by `open_at` or by
//! the versions port's `open_commit`.

use git2::{ErrorCode, Object, Oid, Repository};

const SHORTEST_ID: usize = 4;
const LONGEST_ID: usize = 40;

/// Why no commit was found for a text.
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

/// The commit a pin names by a full or abbreviated hexadecimal id: the commit with this id, or
/// the commit an annotated tag with this id marks.
pub(crate) fn by_id(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    let object = object_with_id(repository, text)?;
    let commit = object.peel_to_commit().map_err(|_| PinProblem::Unknown)?;
    Ok(commit.id())
}

/// The commit whose own id this is, full or abbreviated. The id of anything else is `Unknown`,
/// an annotated tag's too: the versions port answers with the full form of the id it was asked
/// for, never with the id of another object.
pub(crate) fn commit_with_id(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    let object = object_with_id(repository, text)?;
    let commit = object.as_commit().ok_or(PinProblem::Unknown)?;
    Ok(commit.id())
}

/// An abbreviation is `Ambiguous` when it fits several objects of any kind, not only several
/// commits: libgit2 looks an id up before it knows what the object is.
fn object_with_id<'a>(repository: &'a Repository, text: &str) -> Result<Object<'a>, PinProblem> {
    if !looks_like_id(text) {
        return Err(PinProblem::NotAnId);
    }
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

fn looks_like_id(text: &str) -> bool {
    (SHORTEST_ID..=LONGEST_ID).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}
