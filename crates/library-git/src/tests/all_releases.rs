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

// catches: a damaged tag of one template read through that template's own listing answered
// without the release's name or the damage, or failing the listing of a template beside it.
#[test]
fn a_damaged_tag_fails_its_template_listing_naming_it_and_no_other_template() {
    let repository = two_releases_unreadable();
    let library = repository.library();

    let error = library.list_releases("game").expect_err("a damaged tag");

    assert!(error.to_string().contains("\"game@1.0\""), "{error}");
    assert!(error.to_string().contains("git cannot read"), "{error}");
    assert_eq!(library.list_releases("claude-base").map(|r| r.len()), Ok(1));
}
