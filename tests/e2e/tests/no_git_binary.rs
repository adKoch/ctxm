//! The whole library flow runs on a system without a `git` binary (TSK-012, ADR-009). This file holds one
//! test on purpose: it empties `PATH` for its own process, which no other test may share.

use ctxm_core::library::Library;
use std::process::Command;

use ctxm_core::library::{compose_copy, flatten, CopyRequest, LibraryWriter};
use ctxm_e2e::claude_library::claude_workflow_library;

#[test]
fn reading_flattening_and_copying_work_with_an_empty_path() {
    let empty = tempfile::tempdir().expect("temp dir");
    std::env::set_var("PATH", empty.path());
    let missing = Command::new("git").arg("--version").output();
    assert!(missing.is_err(), "the test premise: no git on PATH");
    let (library, commit) = claude_workflow_library();
    let opened = library.open_at(&commit);
    assert_eq!(
        flatten(Library::of(&opened), "game")
            .expect("flattens")
            .entries
            .len(),
        7
    );
    let request = CopyRequest {
        name: "no-git".to_string(),
        sources: vec!["rust".to_string()],
        commit: commit.clone(),
    };
    let plan = compose_copy(Library::of(&opened), &request).expect("composes");
    let stored = opened.store_copy(&plan).expect("stores");
    assert_ne!(stored, commit);
}
