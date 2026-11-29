//! The digits the hostile-id helpers make for the head fit only the head, on a library whose
//! ids are the same on every run. The commit stored for the test shares exactly the head's first
//! four digits with these fixed bytes; one that shared five would fail here on every run, at the
//! helper's panic naming the collision, and the library's text below would need another word. The
//! ids also depend on `FIXED_SECOND` and on the user name `LibraryRepo::init` sets: changing either
//! gives the same chance (1 in 16) of that failure.

use ctxm_core::library::ReleaseStore;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::object_ids::{commit_sharing_digits_with_head, digits_only_the_head_has};

// catches: digits made for the head that another commit of the library also starts with, so a
// test of the head and one object made for it fails as ambiguous.
#[test]
fn digits_made_for_the_head_are_longer_when_another_commit_has_the_heads_first_digits() {
    let library = LibraryRepo::init().signing_at_a_fixed_second();
    library.write(
        "notes.md",
        b"A library whose head has the same id on every run.\n",
    );
    let head = library.commit_all("the only commit");
    let shared_by_two_commits = commit_sharing_digits_with_head(&library);

    let digits = digits_only_the_head_has(&library);

    assert!(digits.len() > shared_by_two_commits.len(), "{digits}");
    let adapter = library.open();
    let opened = adapter.open_commit(&digits);
    let at_commit = opened.expect("no error").expect("the head opened");
    assert_eq!(at_commit.commit, head);
}
