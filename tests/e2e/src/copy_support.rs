//! Helpers for the join-by-copy tests: requests, a ready plan, and a snapshot that proves "nothing changed".

use ctxm_core::library::Library;
use std::path::PathBuf;

use ctxm_core::library::{compose_copy, CopyPlan, CopyRequest};
use ctxm_library_git::GitLibrary;

use crate::library_repo::LibraryRepo;

/// What a refused copy must leave exactly as it was.
pub struct Snapshot {
    head: String,
    statuses: Vec<String>,
    files: Vec<PathBuf>,
}

pub fn snapshot(library: &LibraryRepo) -> Snapshot {
    Snapshot {
        head: library.head(),
        statuses: library.status_lines(),
        files: library.working_tree_files(),
    }
}

pub fn assert_unchanged(library: &LibraryRepo, before: &Snapshot) {
    let after = snapshot(library);
    assert_eq!(after.head, before.head, "no new commit");
    assert_eq!(after.statuses, before.statuses, "same status");
    assert_eq!(after.files, before.files, "no new files");
}

pub fn copy_request(name: &str, sources: &[&str], commit: &str) -> CopyRequest {
    CopyRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
        commit: commit.to_string(),
    }
}

/// The plan that copies `rust` then `game` into `my-game`, pinned to the adapter's commit.
pub fn plan_for_my_game(opened: &GitLibrary) -> CopyPlan {
    let request = copy_request("my-game", &["rust", "game"], &opened.commit());
    compose_copy(Library::of(opened), &request).expect("composes")
}
