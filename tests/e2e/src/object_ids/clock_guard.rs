//! The guard a head helper runs first: no commit or tag object of the library is signed later
//! than `FIXED_SECOND`. Every run is after that second (14 November 2023), so a later signature is
//! the clock's, and an id made from it would change from run to run, with the digits.
//!
//! The ids are collected inside `Odb::foreach` and read after it: git2 catches a panic in that
//! callback and, when the callback returns a positive stop value, does not raise it again.

use git2::{ObjectType, Odb, Oid, Repository};

use crate::library_repo::{LibraryRepo, FIXED_SECOND};

/// Panics, with the object's id, when a commit or tag object of the library is signed (its
/// author, committer or tagger) after `FIXED_SECOND`, or when an object cannot be read.
pub(super) fn assert_no_object_signed_by_the_clock(library: &LibraryRepo) {
    let repository = library.repository();
    let objects = repository.odb().expect("the object store");
    for id in every_object_id(&objects) {
        let signed = latest_signing_second(repository, &objects, id);
        assert!(
            signed.is_none_or(|second| second <= FIXED_SECOND),
            "object {id} is signed by the clock, after `FIXED_SECOND`: build the fixture with \
             `signing_at_a_fixed_second`, add nothing the clock signs, and give no fixed second \
             later than `FIXED_SECOND`"
        );
    }
}

fn every_object_id(objects: &Odb<'_>) -> Vec<Oid> {
    let mut ids = Vec::new();
    let listed = objects.foreach(|id| {
        ids.push(*id);
        true
    });
    listed.expect("every object listed");
    ids
}

/// The latest second a commit or a tag object is signed at; none for any other object, whose
/// content is not read.
fn latest_signing_second(repository: &Repository, objects: &Odb<'_>, id: Oid) -> Option<i64> {
    let (_, kind) = objects
        .read_header(id)
        .unwrap_or_else(|error| refuse_unreadable(id, &error));
    match kind {
        ObjectType::Commit => Some(latest_commit_second(repository, id)),
        ObjectType::Tag => tagger_second(repository, id),
        _ => None,
    }
}

/// The later of a commit's author and committer seconds.
fn latest_commit_second(repository: &Repository, id: Oid) -> i64 {
    let commit = repository
        .find_commit(id)
        .unwrap_or_else(|error| refuse_unreadable(id, &error));
    let authored = commit.author().when().seconds();
    let committed = commit.committer().when().seconds();
    authored.max(committed)
}

/// The second a tag object's tagger signs at; none for a tag without one.
fn tagger_second(repository: &Repository, id: Oid) -> Option<i64> {
    let tag = repository
        .find_tag(id)
        .unwrap_or_else(|error| refuse_unreadable(id, &error));
    let tagger = tag.tagger()?;
    Some(tagger.when().seconds())
}

fn refuse_unreadable(id: Oid, error: &git2::Error) -> ! {
    panic!(
        "the clock guard cannot read object {id} ({error}): a head helper takes only a library \
         whose objects all read"
    )
}
