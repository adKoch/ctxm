//! The order of a template's releases: by numbers, then by release time, the latest first
//! (REQ-010 A1.2, decided a and c).

use super::version_support::version;
use crate::library::{ReleaseRank, ReleaseTime};

/// The versions of `(version, release time in seconds)` in the order every list uses.
fn listed(releases: &[(&str, i64)]) -> Vec<String> {
    let rank = |(text, seconds): &(&str, i64)| {
        ReleaseRank::of(&version(text), ReleaseTime::from_unix_seconds(*seconds))
    };
    let mut ordered = releases.to_vec();
    ordered.sort_by_key(rank);
    ordered.iter().map(|(text, _)| text.to_string()).collect()
}

// catches: versions listed by release time alone (2.0 first), or equal numbers oldest first.
#[test]
fn the_owners_example_lists_2_1_b_then_2_1_a_then_2_0() {
    let released_in_this_order = [("2.1-a", 100), ("2.1-b", 200), ("2.0", 300)];

    let order = listed(&released_in_this_order);

    assert_eq!(order, ["2.1-b", "2.1-a", "2.0"]);
    assert_eq!(order.first().map(String::as_str), Some("2.1-b"));
}

// catches: numbers compared as text, so `2.9` stands above `2.10`.
#[test]
fn numbers_are_compared_as_numbers_whatever_the_release_times() {
    assert_eq!(listed(&[("2.9", 900), ("2.10", 100)]), ["2.10", "2.9"]);
    assert_eq!(listed(&[("9.9", 900), ("10.0", 100)]), ["10.0", "9.9"]);
    assert_eq!(
        listed(&[("2.1.9", 900), ("2.1.10", 100)]),
        ["2.1.10", "2.1.9"]
    );
}

// catches: a version without a third number put below or above the same numbers with `.0`.
#[test]
fn a_missing_third_number_counts_as_zero() {
    assert_eq!(listed(&[("2.1", 900), ("2.1.1", 100)]), ["2.1.1", "2.1"]);
    assert_eq!(listed(&[("2.1", 100), ("2.1.0", 200)]), ["2.1.0", "2.1"]);
    assert_eq!(listed(&[("2.1", 200), ("2.1.0", 100)]), ["2.1", "2.1.0"]);
}

// catches: a version without a suffix always put above its suffixed ones, as SemVer does.
#[test]
fn a_version_without_a_suffix_is_ordered_by_release_time_like_the_others() {
    assert_eq!(listed(&[("2.1", 100), ("2.1-a", 200)]), ["2.1-a", "2.1"]);
    assert_eq!(listed(&[("2.1", 200), ("2.1-a", 100)]), ["2.1", "2.1-a"]);
}

// catches: suffixes ordered by their text when the release times differ.
#[test]
fn the_newer_release_comes_first_whatever_the_suffixes_say() {
    assert_eq!(
        listed(&[("2.1-z", 100), ("2.1-a", 200)]),
        ["2.1-a", "2.1-z"]
    );
}

// catches: a list that changes with the order a store names its tags in, when two releases with
// equal numbers were made in the same second.
#[test]
fn releases_of_the_same_second_have_one_order_however_they_were_found() {
    let found_one_way = listed(&[("2.1-a", 100), ("2.1-b", 100), ("2.1", 100)]);
    let found_another_way = listed(&[("2.1", 100), ("2.1-b", 100), ("2.1-a", 100)]);

    assert_eq!(found_one_way, ["2.1-b", "2.1-a", "2.1"]);
    assert_eq!(found_another_way, found_one_way);
}
