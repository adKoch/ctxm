//! The digits a helper hands out for an object, where another object may already start with
//! them (`objects.rs`).

use super::builder::TestRepository;
use super::objects::MOST_DIGITS;

// catches: the head's first four digits taken as its own when another object already starts
// with them, so a lookup by them is ambiguous for a reason the test did not set up.
#[test]
fn digits_another_object_shares_are_lengthened_until_only_the_object_has_them() {
    let repository = TestRepository::from_fixtures();
    let blob = repository.repository.blob(b"a blob").unwrap().to_string();
    repository.blob_sharing_digits(&blob);

    let digits = repository.digits_only_it_has(&blob);

    assert_eq!(digits.len(), MOST_DIGITS);
    assert_eq!(repository.objects_starting(&digits), 1);
}
