//! A release that fails after its commit was made leaves no new commit on the branch and no new
//! tag, and the index and the working tree as they were: the tag and the branch are moved last,
//! and a failure of the branch takes the tag away (REQ-010 §2.2; the versions port: all or
//! nothing). Each failure is a lock file another git process would hold.

use std::fs;

use ctxm_core::library::{ReleaseError, WriteError};
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_writing::{game_linking_coding, planned, state_of, store};

/// Stores `game` at 1.0 while `.git/<reference>.lock` is held; returns the failure once the
/// library is shown to be as it was.
fn failure_holding_lock(library: &LibraryRepo, reference: &str) -> String {
    let release = planned(library, "game", "1.0");
    let lock = library
        .repository()
        .path()
        .join(format!("{reference}.lock"));
    fs::write(&lock, "").expect("the lock held");
    let before = state_of(library);

    let failed = store(library, &release).expect_err("the release fails");

    assert_eq!(state_of(library), before, "the failure left a change");
    assert!(lock.exists(), "another process's lock was removed");
    match failed {
        ReleaseError::Write(WriteError::Failed(reason)) => reason,
        other => panic!("not a failure to write: {other}"),
    }
}

// catches: a release whose tag cannot be made, left as a commit on the branch with no tag, or
// with the released text staged and on disk.
#[test]
fn a_tag_that_cannot_be_made_leaves_no_commit_on_the_branch() {
    let library = game_linking_coding();

    let reason = failure_holding_lock(&library, "refs/tags/game@1.0");

    assert!(reason.contains("game@1.0.lock"), "{reason}");
}

// catches: a release whose branch cannot move, left as a tag on a commit no branch holds, or as
// a commit on the branch after the failure was reported.
#[test]
fn a_branch_that_cannot_move_takes_the_new_tag_away() {
    let library = game_linking_coding();
    let head = library.repository().head().expect("a branch");
    let branch = head.name().expect("a UTF-8 name").to_string();

    let reason = failure_holding_lock(&library, &branch);

    assert!(reason.contains(&format!("{branch}.lock")), "{reason}");
}
