//! An abbreviated id given to `open_commit` counts only the commits it fits, as the versions
//! port's contract and its double say: several commits are an error, never a guess; objects of
//! other kinds sharing the abbreviation do not count (REQ-010; the versions port).

use ctxm_core::library::{OpenCommitError, ReleaseStore};
use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::object_ids::{
    blobs_sharing_digits_no_commit_has, commit_and_blob_sharing_digits,
    commit_sharing_digits_with_head,
};
use ctxm_e2e::released_templates::coding_released;

// catches: an abbreviation of two commits opened as a guess at one of them, answered as no
// commit, or refused after writing to the library.
#[test]
fn an_abbreviation_that_fits_two_commits_is_an_error_asking_for_more_digits_and_writes_nothing() {
    let (library, _) = coding_released();
    let digits = commit_sharing_digits_with_head(&library);
    let before = snapshot_of(library.path());

    let refused = library.open().open_commit(&digits).err();

    let message = refused.expect("an error, not a library").to_string();
    assert!(
        message.contains(&format!("\"{digits}\" is ambiguous")),
        "{message}"
    );
    assert!(message.contains("use more digits"), "{message}");
    assert_eq!(snapshot_of(library.path()), before, "the refusal wrote");
}

// catches: objects that are no commit counted as commits, so an abbreviation no commit has is
// refused as ambiguous where the contract and the double answer that no commit has it.
#[test]
fn an_abbreviation_that_fits_no_commit_opens_nothing_whatever_else_it_fits() {
    let (library, _) = coding_released();
    let digits = blobs_sharing_digits_no_commit_has(&library);

    let adapter = library.open();

    let opened = adapter.open_commit(&digits).expect("no error");

    assert!(opened.is_none(), "{digits} opened a commit");
}

// catches: an abbreviation that fits one commit and an object of another kind refused as
// ambiguous, or matched against ids in one case only.
#[test]
fn an_abbreviation_that_fits_one_commit_and_another_object_opens_the_commit() {
    let (library, _) = coding_released();
    let commit = commit_and_blob_sharing_digits(&library);
    let upper_case = commit.digits.to_ascii_uppercase();
    assert_ne!(upper_case, commit.digits, "the digits hold no letter");

    let adapter = library.open();

    let opened = adapter.open_commit(&upper_case);

    let at_commit = opened.expect("no error").expect("the commit opened");
    assert_eq!(at_commit.commit, commit.id);
}

// catches: an abbreviation of two commits refused as a failure of the library, which a caller
// cannot tell from a broken repository, so it cannot ask for more digits.
#[test]
fn an_abbreviation_that_fits_two_commits_is_refused_as_ambiguous_naming_it() {
    let (library, _) = coding_released();
    let digits = commit_sharing_digits_with_head(&library);

    let refused = library.open().open_commit(&digits).err();

    assert_eq!(refused, Some(OpenCommitError::Ambiguous { commit: digits }));
}
