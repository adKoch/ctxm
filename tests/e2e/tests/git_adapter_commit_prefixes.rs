//! An abbreviated id given to `open_commit` counts only the commits it fits, as the versions
//! port's contract and its double say: several commits are an error, never a guess; objects of
//! other kinds sharing the abbreviation do not count (REQ-010; the versions port).

use std::collections::HashMap;

use ctxm_core::library::{OpenCommitError, ReleaseStore};
use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::released_templates::coding_released;
use git2::{Oid, Signature, Time};

/// The abbreviation two objects share: four digits that no other object of the library starts
/// with. Every id is fixed: the objects are made from their number alone.
const DIGITS: usize = 4;

/// Makes objects of the two kinds in turn until one of each starts with the same digits, which
/// no other object of the library starts with; returns those digits and the first kind's id.
fn shared_abbreviation(
    library: &LibraryRepo,
    mut first: impl FnMut(u32) -> Oid,
    mut second: impl FnMut(u32) -> Oid,
) -> (String, Oid) {
    let (mut firsts, mut seconds) = (HashMap::new(), HashMap::new());
    for number in 0..100_000 {
        let (one, other) = (first(number), second(number));
        firsts.entry(abbreviation(one)).or_insert(one);
        seconds.entry(abbreviation(other)).or_insert(other);
        for digits in [abbreviation(one), abbreviation(other)] {
            let shared = firsts
                .get(&digits)
                .filter(|_| seconds.contains_key(&digits));
            if let Some(one) = shared.filter(|_| objects_starting(library, &digits) == 2) {
                return (digits, *one);
            }
        }
    }
    panic!("no two objects share an abbreviation");
}

fn abbreviation(id: Oid) -> String {
    id.to_string()[..DIGITS].to_string()
}

fn objects_starting(library: &LibraryRepo, digits: &str) -> usize {
    let objects = library.repository().odb().expect("the object store");
    let mut count = 0;
    let counted = objects.foreach(|id| {
        count += usize::from(id.to_string().starts_with(digits));
        true
    });
    counted.expect("every id read");
    count
}

/// A commit of the library's tree with this number in its message, on no branch.
fn numbered_commit(library: &LibraryRepo, number: u32) -> Oid {
    let repository = library.repository();
    let tree = repository.head().and_then(|head| head.peel_to_tree());
    let signature = Signature::new("Library Owner", "owner@example.test", &Time::new(100, 0));
    let signature = signature.expect("a signature");
    let message = format!("commit {number}");
    let made = repository.commit(
        None,
        &signature,
        &signature,
        &message,
        &tree.expect("a tree"),
        &[],
    );
    made.expect("a commit")
}

fn numbered_blob(library: &LibraryRepo, kind: &str, number: u32) -> Oid {
    let made = library
        .repository()
        .blob(format!("{kind} {number}").as_bytes());
    made.expect("a blob")
}

// catches: an abbreviation of two commits opened as a guess at one of them, answered as no
// commit, or refused after writing to the library.
#[test]
fn an_abbreviation_that_fits_two_commits_is_an_error_asking_for_more_digits_and_writes_nothing() {
    let (library, _) = coding_released();
    let (digits, _) = shared_abbreviation(
        &library,
        |number| numbered_commit(&library, number),
        |number| numbered_commit(&library, number + 100_000),
    );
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
    let (digits, _) = shared_abbreviation(
        &library,
        |number| numbered_blob(&library, "first", number),
        |number| numbered_blob(&library, "second", number),
    );

    let adapter = library.open();

    let opened = adapter.open_commit(&digits).expect("no error");

    assert!(opened.is_none(), "{digits} opened a commit");
}

// catches: an abbreviation that fits one commit and an object of another kind refused as
// ambiguous, or matched against ids in one case only.
#[test]
fn an_abbreviation_that_fits_one_commit_and_another_object_opens_the_commit() {
    let (library, _) = coding_released();
    let (digits, commit) = shared_abbreviation(
        &library,
        |number| numbered_commit(&library, number),
        |number| numbered_blob(&library, "blob", number),
    );

    let adapter = library.open();

    let opened = adapter.open_commit(&digits.to_ascii_uppercase());

    let at_commit = opened.expect("no error").expect("the commit opened");
    assert_eq!(at_commit.commit, commit.to_string());
}

// catches: an abbreviation of two commits refused as a failure of the library, which a caller
// cannot tell from a broken repository, so it cannot ask for more digits.
#[test]
fn an_abbreviation_that_fits_two_commits_is_refused_as_ambiguous_naming_it() {
    let (library, _) = coding_released();
    let (digits, _) = shared_abbreviation(
        &library,
        |number| numbered_commit(&library, number),
        |number| numbered_commit(&library, number + 100_000),
    );

    let refused = library.open().open_commit(&digits).err();

    assert_eq!(refused, Some(OpenCommitError::Ambiguous { commit: digits }));
}
