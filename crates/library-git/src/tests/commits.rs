//! The versions port's `open_commit`: a commit is opened by its own id and by nothing else.

use ctxm_core::library::ReleaseStore;

use super::builder::TestRepository;

// catches: an abbreviation that fits several objects opened as a guess at one of them, or
// answered as a commit the library lacks, which a caller reads as "no such commit".
#[test]
fn an_abbreviation_that_fits_several_objects_is_an_error_asking_for_more_digits() {
    let repository = TestRepository::from_fixtures();
    let prefix = repository.ambiguous_prefix();

    let error = repository.library().open_commit(&prefix).err();

    let message = error.expect("an error, not a library").to_string();
    assert!(message.contains(&format!("\"{prefix}\" is ambiguous")));
    assert!(message.contains("use more digits"), "{message}");
}
