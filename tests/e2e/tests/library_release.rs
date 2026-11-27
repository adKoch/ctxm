//! A release stored in the git library: one commit on the checked-out branch holding the
//! template's released `template.toml`, and on it the annotated tag `<template>@<version>`
//! carrying the release time; the user's other work stays as it was (REQ-010 §2.2, §2.3; the
//! versions port, `store_release`).

use ctxm_core::library::{Release, ReleaseError, ReleaseStore, WriteError};
use ctxm_e2e::library_repo::{manifest_path, LibraryRepo};
use ctxm_e2e::release_writing::{
    game_linking_coding, manifest_on_disk, planned, refused_writing_nothing, store, GAME_RELEASED,
};
use ctxm_e2e::released_templates::{coding_released, commit_template, versions_listed};
use git2::Oid;

/// The text of the template's `template.toml` in the commit.
fn manifest_at(library: &LibraryRepo, id: &str, template: &str) -> String {
    let commit = library.repository().find_commit(oid(id)).expect("a commit");
    let tree = commit.tree().expect("a tree");
    let entry = tree.get_path(manifest_path(template).as_ref());
    let blob = library
        .repository()
        .find_blob(entry.expect("the file").id());
    String::from_utf8(blob.expect("a blob").content().to_vec()).expect("UTF-8")
}

fn oid(id: &str) -> Oid {
    Oid::from_str(id).expect("an id")
}

fn listed_release(library: &LibraryRepo, template: &str, version: &str) -> Release {
    let listed = library.open().list_releases(template).expect("listed");
    let found = listed
        .into_iter()
        .find(|release| release.version.to_string() == version);
    found.expect("the version listed")
}

// catches: a release stored as a tag without the released text, the text left uncommitted, a
// light tag without the release time, a tag on another commit than the one holding the text,
// or an answer other than the release as the listing reads it back.
#[test]
fn a_release_is_one_commit_holding_the_released_text_with_an_annotated_tag_on_it() {
    let library = game_linking_coding();
    let parent = library.head();

    let stored = store(&library, &planned(&library, "game", "1.0")).expect("stored");

    assert_eq!(library.head(), stored.commit);
    let commit = library.repository().find_commit(oid(&stored.commit));
    let parents: Vec<_> = commit.expect("the commit").parent_ids().collect();
    assert_eq!(parents, [oid(&parent)]);
    assert_eq!(manifest_at(&library, &stored.commit, "game"), GAME_RELEASED);
    assert_eq!(manifest_on_disk(&library, "game"), GAME_RELEASED);
    assert!(
        library.status_lines().is_empty(),
        "{:?}",
        library.status_lines()
    );
    let tag = library.repository().find_reference("refs/tags/game@1.0");
    let annotation = tag
        .expect("the tag")
        .peel_to_tag()
        .expect("an annotated tag");
    assert_eq!(annotation.target_id(), oid(&stored.commit));
    let tagger = annotation.tagger().expect("a tagger");
    assert_eq!(tagger.when().seconds(), stored.released_at.unix_seconds());
    assert_eq!(listed_release(&library, "game", "1.0"), stored);
}

// catches: a release that changes no file made as no commit, so it does not move the library's
// identifier and a plan made before it is stored over it (the versions port: every release is
// a change of its own).
#[test]
fn a_release_that_changes_no_file_is_a_commit_of_its_own_and_an_earlier_plan_is_stale() {
    let (library, _) = coding_released();
    commit_template(&library, "coding", "work after 2.0");
    commit_template(&library, "nix", "1.0");
    let parent = library.head();
    let nix = planned(&library, "nix", "1.0");

    let stored = store(&library, &planned(&library, "coding", "3.0")).expect("stored");

    assert_ne!(stored.commit, parent);
    let tree_of = |id: &str| {
        let commit = library.repository().find_commit(oid(id)).expect("a commit");
        commit.tree_id()
    };
    assert_eq!(tree_of(&stored.commit), tree_of(&parent));
    assert_eq!(versions_listed(&library, "coding"), ["3.0", "2.0"]);
    let refused = refused_writing_nothing(&library, &nix);
    assert!(
        matches!(refused, ReleaseError::Write(WriteError::Stale { .. })),
        "{refused}"
    );
}

// catches: a release that stages or overwrites the user's own work beside the template, or
// leaves its own file staged where the commit already holds it.
#[test]
fn a_release_leaves_the_users_other_work_as_it_was() {
    let library = game_linking_coding();
    library.write("notes/untracked.md", b"mine\n");
    library.write(&manifest_path("coding"), b"# edited, not committed\n");
    library.write("notes/staged.md", b"staged\n");
    library.stage("notes/staged.md");
    let before = library.status_lines();

    store(&library, &planned(&library, "game", "1.0")).expect("stored");

    assert_eq!(library.status_lines(), before);
    assert_eq!(
        manifest_on_disk(&library, "coding"),
        "# edited, not committed\n"
    );
}
