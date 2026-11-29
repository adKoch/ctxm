//! The digits a helper hands out for an object, where another object already starts with its
//! first four (`objects.rs`). The fixture's ids are the same on every run, so the blob stored
//! here shares exactly four digits with `a blob` on every run; one that shared five would fail
//! at the helper's panic naming the collision, on every run too.

use super::builder::TestRepository;
use super::objects::MOST_DIGITS;

// catches: the first four digits of an object taken as its own when another object already
// starts with them, so a lookup by them is ambiguous for a reason the test did not set up.
#[test]
fn digits_another_object_shares_are_lengthened_until_only_the_object_has_them() {
    let repository = TestRepository::from_fixtures();
    let blob = repository.repository.blob(b"a blob").unwrap().to_string();
    repository.blob_sharing_digits(&blob);

    let digits = repository.digits_only_it_has(&blob);

    assert_eq!(digits.len(), MOST_DIGITS);
    let found = repository.repository.revparse_single(&digits);
    assert_eq!(found.expect("one object").id().to_string(), blob);
}
