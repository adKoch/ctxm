//! Finding a commit by its id. A pin is a commit id, never a name that can move (ADR-005), so
//! branches, tags and revision expressions such as `HEAD~1` are not accepted, by `open_at` or by
//! the versions port's `open_commit`: both find their commit by the one rule here.

use std::collections::BTreeSet;

use ctxm_core::history::is_commit_id;
use git2::{Commit, ErrorCode, Object, ObjectType, Odb, Oid, Repository};

const FULL_ID: usize = 40;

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

/// The commit whose own id this is, full or abbreviated: the one rule for a pin (`open_at`) and
/// for the versions port (`open_commit`). The id of anything else is `Unknown`, an annotated
/// tag's too: a pin names a commit, never an object that leads to one, and the answer is the
/// full form of the id asked for, never the id of another object. An abbreviation is `Ambiguous`
/// only when it fits several commits; other objects sharing it do not count.
pub(crate) fn commit_with_id(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    match object_with_id(repository, text) {
        Ok(object) => {
            let commit = object.as_commit().map(Commit::id);
            commit.ok_or(PinProblem::Unknown)
        }
        Err(PinProblem::Ambiguous) => only_commit_starting(repository, text),
        Err(problem) => Err(problem),
    }
}

fn object_with_id<'a>(repository: &'a Repository, text: &str) -> Result<Object<'a>, PinProblem> {
    if !is_commit_id(text) {
        return Err(PinProblem::NotAnId);
    }
    let found = if text.len() == FULL_ID {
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

/// libgit2 calls an abbreviation ambiguous before it knows what the objects are, so their kinds
/// are read here. This reads every id the library holds, which only an ambiguous abbreviation
/// costs. An object that cannot be read may be a commit, so a failed read is `Unreadable` with
/// git's cause, never an answer.
fn only_commit_starting(repository: &Repository, text: &str) -> Result<Oid, PinProblem> {
    let objects = repository.odb().map_err(PinProblem::Unreadable)?;
    let fitting = ids_starting(&objects, &text.to_ascii_lowercase());
    let mut commits = Vec::new();
    for id in fitting.map_err(PinProblem::Unreadable)? {
        let (_, kind) = objects.read_header(id).map_err(PinProblem::Unreadable)?;
        commits.extend((kind == ObjectType::Commit).then_some(id));
    }
    match commits.as_slice() {
        [commit] => Ok(*commit),
        [] => Err(PinProblem::Unknown),
        _ => Err(PinProblem::Ambiguous),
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
