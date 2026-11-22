//! The git adapter lists a template's releases from the tags `<template>@<version>` and reads the
//! library as a release's commit holds it (REQ-010 A1.1, A1.2; the versions port).

use ctxm_core::library::{open_version, Release, ReleaseStore, TemplateReference};
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_tags::{release, release_without_tagger, ReleaseTag};
use ctxm_e2e::released_templates::{
    commit_template, release_each, text_of, versions_listed, CODING_AS_ACCEPTED,
    CODING_ORDER_ACCEPTED, CODING_ORDER_BY_TIME_ALONE, CODING_TIMES_AGAINST_COMMITS,
};
use git2::{Signature, Time};

/// When the commit of `commit_authored_earlier` was authored, and when it was committed.
const AUTHORED_AT: i64 = 1_000;
const COMMITTED_AT: i64 = 2_000;

/// The release of that version, as the adapter lists it for `coding`.
fn coding_release(library: &LibraryRepo, version: &str) -> Release {
    let listed = library.open().list_releases("coding").expect("listed");
    listed
        .into_iter()
        .find(|release| release.version.to_string() == version)
        .expect("the version listed")
}

/// Commits the library's tree again on the branch, authored at `AUTHORED_AT` and committed at
/// `COMMITTED_AT`, as a rebase leaves a commit; returns its id.
fn commit_authored_earlier(library: &LibraryRepo) -> String {
    let repository = library.repository();
    let head = repository.head().and_then(|head| head.peel_to_commit());
    let head = head.expect("a commit");
    let signed_at = |seconds| {
        Signature::new(
            "Library Owner",
            "owner@example.test",
            &Time::new(seconds, 0),
        )
    };
    let author = signed_at(AUTHORED_AT).expect("an author");
    let committer = signed_at(COMMITTED_AT).expect("a committer");
    let tree = head.tree().expect("a tree");
    let made = repository.commit(
        Some("HEAD"),
        &author,
        &committer,
        "rebased",
        &tree,
        &[&head],
    );
    made.expect("a commit").to_string()
}

/// The fragment of `coding` in the library as it was at the release, or `None` when `coding`
/// has no such version.
fn coding_text_at(library: &LibraryRepo, release: &str) -> Option<String> {
    let release = TemplateReference::parse(release).expect("a reference");
    let adapter = library.open();
    let at_release = open_version(&adapter, &release).expect("the releases read")?;
    let bytes = at_release
        .read_fragment("coding/notes.md")
        .expect("readable")
        .expect("the fragment");
    Some(String::from_utf8(bytes).expect("UTF-8"))
}

// catches: the owner's order (numbers first, then release time, newest first) not holding
// once the releases are real tags, or a release listed at another commit than the one tagged.
#[test]
fn the_accepted_releases_are_listed_in_the_owners_order_at_their_commits() {
    let library = LibraryRepo::init();
    let commits = release_each(&library, &CODING_AS_ACCEPTED);

    assert_eq!(versions_listed(&library, "coding"), CODING_ORDER_ACCEPTED);
    for (made, commit) in CODING_AS_ACCEPTED.iter().zip(&commits) {
        let listed = coding_release(&library, made.version);
        assert_eq!(&listed.commit, commit, "{}", made.version);
        assert_eq!(listed.released_at.unix_seconds(), made.released_at);
    }
}

// catches: the release time taken from the commit, from the order the tags were made in or
// from their names, instead of the time the tag carries.
#[test]
fn releases_with_equal_numbers_are_ordered_by_the_time_their_tags_carry() {
    let library = LibraryRepo::init();
    release_each(&library, &CODING_TIMES_AGAINST_COMMITS);

    assert_eq!(
        versions_listed(&library, "coding"),
        CODING_ORDER_BY_TIME_ALONE
    );
}

// catches: a release tagged by hand without a time left out, failing the list, or given a
// time of 0 that makes it the oldest whenever it was made, or the time its commit was authored.
#[test]
fn a_release_without_a_time_of_its_own_has_the_time_its_commit_was_committed() {
    let library = LibraryRepo::init();
    commit_template(&library, "coding", "2.0");
    let commit = commit_authored_earlier(&library);
    release(&library, &ReleaseTag::on(&commit, "coding", "2.0"));
    release_without_tagger(&library, &ReleaseTag::on(&commit, "coding", "2.1"));

    for version in ["2.0", "2.1"] {
        let listed = coding_release(&library, version);
        assert_eq!(listed.commit, commit, "{version}");
        assert_eq!(listed.released_at.unix_seconds(), COMMITTED_AT, "{version}");
    }
}

// catches: a released version read from the library as it is now, so the version changes
// when its template is edited after the release.
#[test]
fn a_version_is_read_as_its_commit_holds_it_whatever_was_committed_since() {
    let library = LibraryRepo::init();
    let released = commit_template(&library, "coding", "2.0");
    release(
        &library,
        &ReleaseTag::on(&released, "coding", "2.0").at(100),
    );
    commit_template(&library, "coding", "work after 2.0");

    let at_release = coding_text_at(&library, "coding@2.0");

    assert_eq!(at_release, Some(text_of("coding", "2.0")));
    assert_eq!(coding_text_at(&library, "coding@2.1"), None);
}
