//! The grammar of a version (REQ-010 A1.1, decided a and b) and its abuse cases: a version
//! becomes part of a git tag name, so everything outside the grammar is refused by name.

use super::version_support::version;
use crate::library::{Version, VersionProblem};

fn refused(text: &str) -> VersionProblem {
    Version::parse(text).expect_err(text).problem()
}

fn assert_all_refused(texts: &[&str], problem: VersionProblem) {
    for text in texts {
        assert_eq!(refused(text), problem, "{text:?}");
    }
}

// catches: a version that reads back in another spelling, so a tag differs from what was typed.
#[test]
fn two_or_three_numbers_with_an_optional_suffix_read_back_as_written() {
    for text in [
        "2.0",
        "0.0",
        "2.1.3",
        "2.1-a",
        "2.1-b",
        "2.1.0-rc.1",
        "2.1-some-thing",
        "1.0-A.b-9",
        "2.0-lock",
        "4294967295.0.4294967295",
    ] {
        assert_eq!(version(text).to_string(), text);
    }
}

// catches: `2.1` and `2.1.0` folded into one version, though they are two tags.
#[test]
fn a_third_number_that_was_not_written_counts_as_zero_and_stays_unwritten() {
    assert_eq!(version("2.1").numbers(), [2, 1, 0]);
    assert_eq!(version("2.1").numbers(), version("2.1.0").numbers());
    assert_ne!(version("2.1"), version("2.1.0"));
}

// catches: a version with a path separator reaches a tag name and names a ref elsewhere.
#[test]
fn a_version_with_a_path_separator_is_refused() {
    let leaving = ["2.0/../x", "/", "\\", "2.0/x", "2.0\\x", "../2.0"];

    assert_all_refused(&leaving, VersionProblem::ForbiddenCharacter);
}

// catches: `.` or `..` taken as a version.
#[test]
fn dots_alone_are_refused() {
    assert_all_refused(&[".", "..", "..."], VersionProblem::NotNumbers);
}

// catches: a version that forges a line in a message, or hides a character in a tag name.
#[test]
fn whitespace_control_and_invisible_characters_are_refused() {
    let hidden = [
        " 2.0",
        "2.0 ",
        "2. 0",
        "2.0\t",
        "2.0\n",
        "2.0\r\n",
        "2.0\0",
        "2.0\u{1b}[31m",
        "2.0\u{202e}",
        "2.0\u{200b}",
        "2.0\u{a0}",
    ];

    assert_all_refused(&hidden, VersionProblem::ForbiddenCharacter);
}

// catches: a version holding `@`, after which the last `@` no longer splits a name from it.
#[test]
fn an_at_sign_is_never_part_of_a_version() {
    assert_all_refused(
        &["2.0@1.1", "@", "2.0@", "@2.0"],
        VersionProblem::ForbiddenCharacter,
    );
}

// catches: a version git reads as another commit, a range or a pattern once it is a tag.
#[test]
fn characters_git_reads_specially_in_a_tag_name_are_refused() {
    let special = [
        "2.0~1", "2.0^", "2.0^{}", "2.0:x", "2.0?", "2.0*", "2.0[x", "2.0-a{1}", "2.0+x", "2.0_x",
    ];

    assert_all_refused(&special, VersionProblem::ForbiddenCharacter);
}

// catches: a version in other digits or letters that reads like an ASCII one, as a second tag.
#[test]
fn digits_and_letters_of_other_scripts_are_refused() {
    let arabic_indic = "\u{662}.\u{660}";
    let full_width = "\u{ff12}.\u{ff10}";
    let cyrillic_suffix = "2.1-\u{430}";

    assert_all_refused(
        &[arabic_indic, full_width, cyrillic_suffix, "2.1-\u{e9}"],
        VersionProblem::ForbiddenCharacter,
    );
}

// catches: `2` or `2.0.0.0` tagged; a leading `-` that a command would read as an option.
#[test]
fn anything_but_two_or_three_numbers_before_the_suffix_is_refused() {
    let not_numbers = [
        "2", "2.0.0.0", "2.", ".0", "2..0", "a.b", "2.x", "2.1a", "v2.0", "-2.0", "-", "-a",
        "--2.0", "2-a",
    ];

    assert_all_refused(&not_numbers, VersionProblem::NotNumbers);
}

// catches: `2.01` and `2.1` released as two tags of one version.
#[test]
fn a_number_with_a_leading_zero_is_refused() {
    assert_all_refused(
        &["02.0", "2.01", "2.0.00", "00.1"],
        VersionProblem::LeadingZero,
    );
    assert_eq!(version("0.10.0").numbers(), [0, 10, 0]);
}

// catches: a number past the largest one wraps around and orders as a small version.
#[test]
fn a_number_that_overflows_is_refused() {
    let overflowing = [
        "4294967296.0",
        "2.99999999999999999999",
        "2.0.18446744073709551616",
    ];

    assert_all_refused(&overflowing, VersionProblem::NumberTooLarge);
}

// catches: a tag name with `..` or a closing dot, which git refuses after the release is planned.
#[test]
fn an_empty_suffix_or_suffix_part_is_refused() {
    assert_eq!(refused("2.0-"), VersionProblem::EmptySuffix);
    assert_all_refused(
        &["2.0-a..b", "2.0-.a", "2.0-a.", "2.0-.", "2.0-.."],
        VersionProblem::EmptySuffixPart,
    );
}

// catches: a release planned under a tag name git refuses (`coding@2.0-x.lock`).
#[test]
fn a_version_ending_like_a_git_lock_file_is_refused() {
    let lock_endings = ["2.0-x.lock", "2.0-x.LOCK", "2.1.0-rc.1.Lock"];

    assert_all_refused(&lock_endings, VersionProblem::LockEnding);
    assert_eq!(version("2.0-x.lock.b").to_string(), "2.0-x.lock.b");
    assert_eq!(version("2.0-lock").to_string(), "2.0-lock");
}

// catches: an empty version tagged as `coding@`, or a version too long for a tag's file name.
#[test]
fn an_empty_or_over_long_version_is_refused() {
    let longest = format!("2.0-{}", "a".repeat(60));
    let too_long = format!("{longest}a");

    assert_eq!(refused(""), VersionProblem::Empty);
    assert_eq!(version(&longest).to_string(), longest);
    assert_eq!(refused(&too_long), VersionProblem::TooLong);
}

// catches: a version that forges an `error:` line, or floods the terminal, through its refusal.
#[test]
fn the_refusal_names_the_version_escaped_on_one_line_and_cut() {
    let forging = Version::parse("2.0\nerror: forged")
        .unwrap_err()
        .to_string();
    let flooding = Version::parse(&"9".repeat(100_000))
        .unwrap_err()
        .to_string();

    assert_eq!(forging.lines().count(), 1);
    assert!(forging.contains("`2.0\\nerror: forged`"), "{forging}");
    assert!(flooding.len() < 200, "{}", flooding.len());
}
