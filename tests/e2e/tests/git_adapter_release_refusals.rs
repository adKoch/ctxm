//! A release that marks no commit is refused, and a refusal leaves the library as it was: every
//! file of the repository folder, `.git` included, byte for byte. A tag that is no release is
//! left out without being repaired (REQ-010; the versions port; `.claude/rules/network-security.md`
//! rules 3 and 13).

use ctxm_core::library::ReleaseStore;
use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_tags::{
    move_release, release, release_following_branch, release_in_damaged_file, release_on_blob,
    release_on_damaged_object, release_on_missing_object, release_on_tree, release_packed,
    tag_outside_grammar, ReleaseTag,
};
use ctxm_e2e::released_templates::{coding_released, commit_template, versions_listed};

/// The refusal of listing the template's releases, once it is shown to have written nothing.
fn refusal_writing_nothing(library: &LibraryRepo, template: &str) -> String {
    let before = snapshot_of(library.path());
    let listed = library.open().list_releases(template);
    let refused = listed.expect_err("a release that marks no commit is refused");
    assert_eq!(snapshot_of(library.path()), before, "the refusal wrote");
    refused.to_string()
}

// catches: a release on a tree or a blob left out as if the version did not exist, read as a
// commit, or repaired or deleted while it is refused.
#[test]
fn a_release_on_a_tree_or_a_blob_is_an_error_that_names_it_and_writes_nothing() {
    let (library, _) = coding_released();
    let commit = commit_template(&library, "nix", "1.0");
    release_on_tree(&library, &ReleaseTag::on(&commit, "coding", "2.1").at(200));
    release_on_blob(&library, &ReleaseTag::on(&commit, "nix", "1.0"));
    release(&library, &ReleaseTag::on(&commit, "team", "1.0").at(100));

    let on_tree = refusal_writing_nothing(&library, "coding");
    let on_blob = refusal_writing_nothing(&library, "nix");

    assert!(
        on_tree.contains("\"coding@2.1\" marks no commit"),
        "{on_tree}"
    );
    assert!(on_tree.contains("names a tree"), "{on_tree}");
    assert!(on_blob.contains("\"nix@1.0\" marks no commit"), "{on_blob}");
    assert!(on_blob.contains("names a blob"), "{on_blob}");
    assert_eq!(on_tree.lines().count(), 1);
    assert_eq!(versions_listed(&library, "team"), ["1.0"]);
}

// catches: a release that follows a branch listed at whatever the branch holds today, so a
// released version changes with every commit; or the tag turned into a plain one while refused.
#[test]
fn a_release_that_follows_a_branch_is_an_error_and_writes_nothing() {
    let (library, commit) = coding_released();
    release_following_branch(&library, &ReleaseTag::on(&commit, "coding", "2.1"));

    let message = refusal_writing_nothing(&library, "coding");

    assert!(
        message.contains("\"coding@2.1\" marks no commit"),
        "{message}"
    );
    assert!(message.contains("follows another reference"), "{message}");
}

// catches: a release naming an object the library lacks left out as no such version.
#[test]
fn a_release_on_an_object_the_library_lacks_is_an_error_and_writes_nothing() {
    let (library, _) = coding_released();
    let missing = "f".repeat(40);
    release_on_missing_object(&library, &ReleaseTag::on(&missing, "coding", "2.1"));

    let message = refusal_writing_nothing(&library, "coding");

    assert!(
        message.contains("names an object the library lacks"),
        "{message}"
    );
}

// catches: a damaged tag file skipped as libgit2's listing skips it, so the release reads as no
// such version, or as the older packed copy of the tag below the file: a moved release listed
// at a commit it no longer marks.
#[test]
fn a_release_whose_tag_file_is_damaged_is_an_error_whatever_is_packed_below_it() {
    let (library, first) = coding_released();
    let second = commit_template(&library, "coding", "2.1");
    release_packed(&library, &ReleaseTag::on(&first, "coding", "2.1"));
    release_in_damaged_file(&library, &ReleaseTag::on(&second, "coding", "2.1"));
    release_in_damaged_file(&library, &ReleaseTag::on(&second, "group/inner", "1.0"));

    let over_packed = refusal_writing_nothing(&library, "coding");
    let nested = refusal_writing_nothing(&library, "group/inner");

    for (message, release) in [(over_packed, "coding@2.1"), (nested, "group/inner@1.0")] {
        assert!(
            message.contains(&format!("\"{release}\" marks no commit")),
            "{message}"
        );
        assert!(message.contains("is a file git cannot read"), "{message}");
    }
}

// catches: git's failure to read a tag object reported as a missing object, with advice about
// the tag that does not fit a broken object store.
#[test]
fn a_release_whose_tag_object_git_cannot_read_is_an_error_with_gits_cause() {
    let (library, commit) = coding_released();
    release_on_damaged_object(&library, &ReleaseTag::on(&commit, "coding", "2.1").at(200));

    let message = refusal_writing_nothing(&library, "coding");

    assert!(
        message.contains("\"coding@2.1\" cannot be read: "),
        "{message}"
    );
    assert!(!message.contains("lacks"), "{message}");
    assert!(!message.contains("put the tag back"), "{message}");
}

// catches: a listing that repairs, deletes or packs the tags it leaves out or reads (a tag
// outside the grammar, a moved release, `packed-refs`).
#[test]
fn a_listing_that_leaves_tags_out_writes_nothing() {
    let (library, first) = coding_released();
    tag_outside_grammar(&library, "coding@2.0^{}", &first);
    let second = commit_template(&library, "coding", "forged 2.0");
    move_release(&library, &ReleaseTag::on(&second, "coding", "2.0").at(100));
    release_packed(&library, &ReleaseTag::on(&first, "coding", "1.0").at(50));
    let before = snapshot_of(library.path());

    let listed = library.open().list_releases("coding").expect("listed");

    assert_eq!(listed.len(), 2);
    assert_eq!(snapshot_of(library.path()), before);
}
