//! Finding a commit by its id. A pin is a commit id, never a name that can move (ADR-005), so
//! branches, tags and revision expressions such as `HEAD~1` are not accepted, by `open_at` or by
//! the versions port's `open_commit`.

use std::collections::BTreeSet;

use ctxm_core::library::OpenCommitError;
use git2::{ErrorCode, Object, ObjectType, Odb, Oid, Repository};

use crate::tree::failure;

const SHORTEST_ID: usize = 4;
const LONGEST_ID: usize = 40;
/// What a failure to read the objects while telling their kinds apart is about, in place of a
/// path.
const OBJECTS: &str = "the library's objects";

/// Why no commit was found for a text.
pub(crate) enum PinProblem {
    NotAnId,
    Unknown,
    Ambiguous,
    /// Git could not read the objects; its error is the cause.
    Unreadable(git2::Error),
}

/// The commit `HEAD` points to, or `None` in a repository without commits.
pub(crate) fn current(repository: &Repository) -> Option<Oid> {
    let head = repository.head().ok()?;
    head.peel_to_commit().ok().map(|commit| commit.id())
}

/// The commit a pin names by a full or abbreviated hexadecimal id: the commit with this id, or
/// the commit an annotated tag with this id marks. An abbreviation that fits several objects of
/// any kind is `Ambiguous`.
pub(crate) fn by_id(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    let object = object_with_id(repository, text)?;
    let commit = object.peel_to_commit().map_err(|_| PinProblem::Unknown)?;
    Ok(commit.id())
}

/// The commit whose own id this is, full or abbreviated, or `None`: the id of anything else
/// opens nothing, an annotated tag's too, since the versions port answers with the full form of
/// the id it was asked for, never with the id of another object. As the port's contract says,
/// an abbreviation is `Ambiguous` only when it fits several commits; other objects sharing it do
/// not count.
pub(crate) fn commit_with_id(
    repository: &Repository,
    text: &str,
) -> Result<Option<Oid>, OpenCommitError> {
    match object_with_id(repository, text) {
        Ok(object) => Ok(object.as_commit().map(|commit| commit.id())),
        Err(PinProblem::Ambiguous) => only_commit_starting(repository, text),
        Err(PinProblem::NotAnId | PinProblem::Unknown) => Ok(None),
        Err(PinProblem::Unreadable(error)) => Err(unreadable(error)),
    }
}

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
        ErrorCode::NotFound => PinProblem::Unknown,
        _ => PinProblem::Unreadable(error),
    })
}

fn looks_like_id(text: &str) -> bool {
    (SHORTEST_ID..=LONGEST_ID).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// libgit2 calls an abbreviation ambiguous before it knows what the objects are, so their kinds
/// are read here. This reads every id the library holds, which only an ambiguous abbreviation
/// costs. An object that cannot be read may be a commit, so a failed read is an error with
/// git's cause, never an answer.
fn only_commit_starting(
    repository: &Repository,
    text: &str,
) -> Result<Option<Oid>, OpenCommitError> {
    let objects = repository.odb().map_err(unreadable)?;
    let fitting = ids_starting(&objects, &text.to_ascii_lowercase()).map_err(unreadable)?;
    let mut commits = Vec::new();
    for id in fitting {
        let (_, kind) = objects.read_header(id).map_err(unreadable)?;
        commits.extend((kind == ObjectType::Commit).then_some(id));
    }
    match commits.as_slice() {
        [commit] => Ok(Some(*commit)),
        [] => Ok(None),
        _ => Err(OpenCommitError::Ambiguous {
            commit: text.to_string(),
        }),
    }
}

/// Each id once: an object may be kept both loose and in a pack.
fn ids_starting(objects: &Odb<'_>, prefix: &str) -> Result<BTreeSet<Oid>, git2::Error> {
    let mut fitting = BTreeSet::new();
    objects.foreach(|id| {
        if id.to_string().starts_with(prefix) {
            fitting.insert(*id);
        }
        true
    })?;
    Ok(fitting)
}

fn unreadable(error: git2::Error) -> OpenCommitError {
    OpenCommitError::Store(failure(OBJECTS, error))
}
