//! Every template's releases from one reading of the tags (`list_all_releases`), where a
//! release cannot be read: what only a repository can hold, beside the contract cases both
//! sides run (`release_store_contract.rs`).

use std::fs;

use ctxm_core::library::ReleaseStore;

use super::builder::TestRepository;

/// `claude-base` released as 1.0; `rust@1.0` tagged on a blob, and `game@1.0` a tag file git
/// cannot read.
fn two_releases_unreadable() -> TestRepository {
    let repository = TestRepository::from_fixtures();
    repository.tag_head("claude-base@1.0", 100);
    let blob = repository.repository.blob(b"no commit").unwrap();
    let tagged =
        repository
            .repository
            .reference("refs/tags/rust@1.0", blob, false, "a tag on a blob");
    tagged.unwrap();
    let damaged = repository.path().join(".git/refs/tags/game@1.0");
    fs::write(damaged, "not an id\n").unwrap();
    repository
}

// catches: a release that cannot be read ending the one listing for every template, or left
// out of it, so the library status stops at another template's tag or shows a released
// template as never released.
#[test]
fn a_release_that_cannot_be_read_fails_its_own_template_alone_as_its_own_listing_does() {
    let repository = two_releases_unreadable();
    let library = repository.library();

    let all = library.list_all_releases().expect("the tags are listed");

    for template in ["claude-base", "rust", "game", "never-released"] {
        assert_eq!(
            all.of(template),
            library.list_releases(template),
            "{template}"
        );
    }
    assert_eq!(all.of("claude-base").map(|releases| releases.len()), Ok(1));
    let unreadable = |template| all.of(template).expect_err("unreadable").to_string();
    assert!(unreadable("rust").contains("names a blob"), "rust");
    assert!(unreadable("game").contains("git cannot read"), "game");
}

/// `game@1.0` a tag file git cannot read, in a repository whose list of packed references git
/// cannot read, so git fails to list the tags at all. libgit2 reports that list as unreadable
/// only to the first listing of an opened repository, so each listing opens its own.
fn damaged_tag_and_tags_unlisted() -> TestRepository {
    let repository = TestRepository::from_fixtures();
    let damaged = repository.path().join(".git/refs/tags/game@1.0");
    fs::write(damaged, "not an id\n").unwrap();
    let packed = repository.path().join(".git/packed-refs");
    fs::write(packed, "not a packed reference\n").unwrap();
    repository
}

// catches: a single template's listing answering its damaged tag where git cannot list the
// tags, while the listing of every template answers that failure, so the two disagree on what
// is wrong with the library.
#[test]
fn a_damaged_tag_where_git_cannot_list_the_tags_fails_its_listing_as_the_tags_unlisted() {
    let repository = damaged_tag_and_tags_unlisted();

    let listed = repository.library().list_releases("game");

    let error = listed.expect_err("the tags unlisted").to_string();
    assert!(error.contains("the library's tags"), "{error}");
    assert!(!error.contains("game@1.0"), "{error}");
    let all = repository.library().list_all_releases().err();
    assert_eq!(all.map(|failed| failed.to_string()), Some(error));
}
