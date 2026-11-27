//! What one tag marks: the commit of a release and the release time.
//!
//! A release is a tag on a commit, made lightly (the tag is the commit's id) or annotated (a tag
//! object, or a row of them, ending at the commit). Anything else is `Unreadable`: nothing is
//! guessed for a version that exists and cannot be read.

use std::fmt;

use ctxm_core::library::escaped;
use git2::{Commit, ErrorCode, Object, ObjectType, Oid, Reference, Repository};

/// The commit a tag marks now and the release time it carries.
pub(super) struct Marked {
    pub(super) commit: Oid,
    /// Seconds since the Unix epoch.
    pub(super) released_at: i64,
}

/// Why a tag marks no commit.
pub(super) enum Unreadable {
    /// The tag follows another reference (a branch): it would move with it.
    FollowsAReference,
    /// The object the tag names, or one on the way to a commit, is not in the repository.
    MissingObject,
    /// The tag ends at a tree or a blob.
    NotACommit(ObjectType),
    /// The tag's file holds nothing git reads as a reference (`loose.rs`).
    DamagedFile,
    /// Git could not read an object on the way, and not because it is missing: its message,
    /// printed as every message of git is (`tree::failure`), says why.
    Failed(git2::Error),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FollowsAReference => formatter.write_str("follows another reference"),
            Self::MissingObject => formatter.write_str("names an object the library lacks"),
            Self::NotACommit(kind) => write!(formatter, "names a {kind}"),
            Self::DamagedFile => formatter.write_str("is a file git cannot read"),
            Self::Failed(error) => {
                write!(formatter, "cannot be read: {}", escaped(error.message()))
            }
        }
    }
}

/// Reads what the tag marks now: a tag that was moved is read where it is.
pub(super) fn read(repository: &Repository, tag: &Reference<'_>) -> Result<Marked, Unreadable> {
    let named = tag.target().ok_or(Unreadable::FollowsAReference)?;
    let object = repository
        .find_object(named, None)
        .map_err(unreadable_object)?;
    let commit = marked_commit(&object)?;
    Ok(Marked {
        commit: commit.id(),
        released_at: time_recorded(&object).unwrap_or_else(|| commit.time().seconds()),
    })
}

/// The commit itself, or the commit at the end of a row of tag objects.
fn marked_commit<'a>(object: &Object<'a>) -> Result<Commit<'a>, Unreadable> {
    let end = match object.as_tag() {
        Some(annotation) => annotation.peel().map_err(unreadable_object)?,
        None => object.clone(),
    };
    let kind = end.kind().unwrap_or(ObjectType::Any);
    end.into_commit().map_err(|_| Unreadable::NotACommit(kind))
}

fn unreadable_object(error: git2::Error) -> Unreadable {
    match error.code() {
        ErrorCode::NotFound => Unreadable::MissingObject,
        _ => Unreadable::Failed(error),
    }
}

/// The time an annotated tag records. A tag made lightly has no object to record one, and a
/// tag object may lack its tagger line: such a release has the time of its commit (the
/// committer's).
fn time_recorded(object: &Object<'_>) -> Option<i64> {
    let tagger = object.as_tag()?.tagger()?;
    Some(tagger.when().seconds())
}
