//! `ReleaseStore`: which releases a template has, and the library at a commit.

use super::super::port::{OpenCommitError, Release, ReleaseStore, ReleaseTime, Version};
use super::super::Side;
use super::{by_version, coding_at, listed, ContractSide};

fn release(version: &str, commit: &str, second: i64) -> Release {
    Release {
        version: Version::parse(version).expect("a version"),
        commit: commit.to_string(),
        released_at: ReleaseTime::from_unix_seconds(second),
    }
}

/// `coding` released as 2.0 at its first commit and as 2.1 at its second, beside releases of
/// two templates named almost like it; with the two commits.
fn coding_released_twice() -> (Side, [String; 2]) {
    let first = Side::holding_coding("# one\n").with_release("coding", "2.0", 100);
    let first_commit = first.commit();
    let library = first
        .with_commit("# two\n")
        .with_release("coding", "2.1", 200)
        .with_release("coding-extra", "1.0", 300)
        .with_release("Coding", "9.0", 400);
    let second_commit = library.commit();
    (library, [first_commit, second_commit])
}

// catches: a release of another template listed (a name that starts the same, or differs in
// case), a release left out, or one listed with another commit or time than it marks.
#[test]
fn a_templates_releases_are_listed_with_their_commits_and_times_and_no_other_templates() {
    let (library, [first, second]) = coding_released_twice();

    let coding = listed(&library, "coding");

    let expected = [release("2.0", &first, 100), release("2.1", &second, 200)];
    assert_eq!(coding, expected);
    assert_eq!(
        listed(&library, "coding-extra"),
        [release("1.0", &second, 300)]
    );
    assert_eq!(listed(&library, "Coding"), [release("9.0", &second, 400)]);
    assert_eq!(listed(&library, "nix"), []);
}

// catches: the one listing of every template answering otherwise than a template's own (a
// release left out, or put under another template), so the library status and `show` differ.
#[test]
fn every_template_is_listed_at_once_as_it_is_listed_alone() {
    let (library, _) = coding_released_twice();

    let all = library.store().list_all_releases().expect("listed");

    for template in ["coding", "coding-extra", "Coding", "nix"] {
        let at_once = all.of(template).expect("listed");
        assert_eq!(
            by_version(at_once),
            listed(&library, template),
            "{template}"
        );
    }
}

// catches: a release listed with a commit that `open_commit` does not open, or a commit opened
// as the library is now, so a released version changes when its template is edited.
#[test]
fn a_listed_release_opens_the_library_as_it_was_at_its_commit() {
    let (library, _) = coding_released_twice();

    let texts: Vec<Option<String>> = listed(&library, "coding")
        .iter()
        .map(|release| coding_at(&library, &release.commit))
        .collect();

    assert_eq!(
        texts,
        [Some("# one\n".to_string()), Some("# two\n".to_string())]
    );
}

/// The full id `open_commit` reports for the text, or `None` when it opens no commit.
fn opened_id(library: &Side, commit: &str) -> Option<String> {
    let opened = library.store().open_commit(commit);
    let at_commit = opened.unwrap_or_else(|error| panic!("{error}"));
    at_commit.map(|at_commit| at_commit.commit)
}

// catches: an abbreviated or capitalised commit id that one side opens and the other finds no
// commit for, or an opened commit whose full id a lock cannot learn.
#[test]
fn a_commit_is_opened_by_its_full_id_or_an_abbreviation_in_either_case() {
    let (library, [first, second]) = coding_released_twice();

    for full in [&first, &second] {
        let upper = full[..7].to_ascii_uppercase();
        assert_eq!(opened_id(&library, full).as_ref(), Some(full));
        assert_eq!(opened_id(&library, &full[..7]).as_ref(), Some(full));
        assert_eq!(opened_id(&library, &upper).as_ref(), Some(full));
    }
}

// catches: a name that can move followed as a commit (a branch, `HEAD`, a release's own tag),
// too few or too many digits taken as an id, or an id no commit has opened as some commit.
#[test]
fn nothing_but_the_id_of_a_commit_the_library_holds_opens_one() {
    let (library, [_, now]) = coding_released_twice();
    let too_long = format!("{now}0");
    let no_commit = "f".repeat(40);

    for text in [
        &now[..3],
        too_long.as_str(),
        no_commit.as_str(),
        "HEAD",
        "main",
        "master",
        "coding@2.1",
        "",
    ] {
        assert_eq!(opened_id(&library, text), None, "{text}");
    }
}

// catches: an abbreviation that fits several commits opened as a guess at one of them, found
// as no commit, or answered as a failure of the store, so a caller cannot ask for more digits.
#[test]
fn an_abbreviation_that_fits_several_commits_is_refused_as_ambiguous() {
    let (library, digits) = Side::holding_coding("# one\n").with_commits_sharing_digits();

    let refused = library.store().open_commit(&digits).err();

    assert_eq!(refused, Some(OpenCommitError::Ambiguous { commit: digits }));
}
