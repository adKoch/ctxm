//! Tags are input from outside: any git user of the library can make, move or forge one. The
//! git adapter lists as a template's releases only what the core's grammar reads as
//! `<template>@<version>` (REQ-010; the versions port; `.claude/rules/network-security.md` rules
//! 1 to 3). Its refusals: `git_adapter_release_refusals.rs`.

use ctxm_core::library::ReleaseStore;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_tags::{
    move_release, release, release_packed, tag_outside_grammar, ReleaseTag,
};
use ctxm_e2e::released_templates::{coding_released, commit_template, versions_listed};

/// The commit the adapter lists for each version of the template, in no order.
fn commits_listed(library: &LibraryRepo, template: &str) -> Vec<(String, String)> {
    let listed = library.open().list_releases(template);
    listed
        .unwrap_or_else(|error| panic!("{template}: {error}"))
        .into_iter()
        .map(|release| (release.version.to_string(), release.commit))
        .collect()
}

// catches: a list of tags that comes back empty beside one name git refuses (libgit2's
// `tag_names`), hiding every honest release; or a name outside the grammar repaired into a
// version.
#[test]
fn tags_outside_the_grammar_are_left_out_and_hide_no_release() {
    let (library, commit) = coding_released();
    for forged in [
        "coding@../x",
        "coding@2.0^{}",
        "coding@2",
        "coding@v2.0",
        "coding@2.0-",
        "coding@02.0",
        "coding@2.0 ",
        "coding@",
        "@2.0",
    ] {
        tag_outside_grammar(&library, forged, &commit);
    }

    assert_eq!(versions_listed(&library, "coding"), ["2.0"]);
}

// catches: releases matched by the start of the tag's name or split at the first `@`, so
// `coding` shows the versions of `coding-extra`, or a name holding `@` loses its releases.
#[test]
fn a_release_is_listed_only_for_the_template_its_tag_names() {
    let (library, commit) = coding_released();
    for (template, version) in [
        ("coding-extra", "1.0"),
        ("group/inner", "1.0"),
        ("team@2.0", "1.1"),
        ("team", "3.0"),
        ("Coding", "9.0"),
    ] {
        release(
            &library,
            &ReleaseTag::on(&commit, template, version).at(100),
        );
    }

    assert_eq!(versions_listed(&library, "coding"), ["2.0"]);
    assert_eq!(versions_listed(&library, "coding-extra"), ["1.0"]);
    assert_eq!(versions_listed(&library, "group/inner"), ["1.0"]);
    assert_eq!(versions_listed(&library, "group"), [""; 0]);
    assert_eq!(versions_listed(&library, "team"), ["3.0"]);
    let of_team_2_0 = commits_listed(&library, "team@2.0");
    assert_eq!(of_team_2_0, [("1.1".to_string(), commit)]);
}

// catches: a moved release listed at a commit remembered from before (a cache, a packed
// copy), so the core cannot see that the version moved and refuse it.
#[test]
fn a_moved_release_is_listed_at_the_commit_its_tag_names_now() {
    let (library, first) = coding_released();
    let adapter = library.open();
    let before = adapter.list_releases("coding").expect("listed");
    let second = commit_template(&library, "coding", "forged 2.0");
    move_release(&library, &ReleaseTag::on(&second, "coding", "2.0").at(100));

    let after = adapter.list_releases("coding").expect("listed");

    assert_eq!(before[0].commit, first);
    assert_eq!(after[0].commit, second);
    assert_eq!(commits_listed(&library, "coding")[0].1, second);
}

// catches: the releases of a template named `<name>@<version>/<more>` mixed with the release
// `<name>@<version>` it sits below: git cannot hold both tags as files, so only a reader of
// packed references ever meets the pair.
#[test]
fn a_template_named_below_a_release_keeps_its_own_releases() {
    let library = LibraryRepo::init();
    let commit = commit_template(&library, "coding", "2.0");
    commit_template(&library, "coding@2.0/extra", "1.0");
    release_packed(&library, &ReleaseTag::on(&commit, "coding", "2.0").at(100));

    assert_eq!(versions_listed(&library, "coding"), ["2.0"]);
    assert!(commits_listed(&library, "coding@2.0/extra").is_empty());

    release_packed(
        &library,
        &ReleaseTag::on(&commit, "coding@2.0/extra", "1.0"),
    );

    assert_eq!(versions_listed(&library, "coding"), ["2.0"]);
    let below = commits_listed(&library, "coding@2.0/extra");
    assert_eq!(below, [("1.0".to_string(), commit)]);
}
