//! The digits the hostile-id helpers hand out fit only the objects they made them for.

use ctxm_core::library::ReleaseStore;
use ctxm_e2e::object_ids::{blob_sharing_digits_with_head, commit_sharing_digits_with_head};
use ctxm_e2e::released_templates::coding_released;

// catches: digits that also fit another commit of the fixture, so a test of one commit and a blob
// fails as ambiguous for the clock's choice of ids, about once in 65536 runs per other commit.
#[test]
fn digits_made_for_the_head_are_longer_when_another_commit_has_the_heads_first_digits() {
    let (library, head) = coding_released();
    let shared_by_two_commits = commit_sharing_digits_with_head(&library);

    let digits = blob_sharing_digits_with_head(&library);

    assert!(digits.len() > shared_by_two_commits.len(), "{digits}");
    assert!(head.starts_with(&digits), "{digits}");
    let adapter = library.open();
    let opened = adapter.open_commit(&digits);
    let at_commit = opened.expect("no error").expect("the head opened");
    assert_eq!(at_commit.commit, head);
}
