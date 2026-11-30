//! The clash word lists against the enums they name: `pin_words` and `clash_state_words` hold
//! the name of every `LayerPin` and of every `PlanClashes`, each once, in the order of the arms.

use super::*;
use crate::library::{LibraryError, Release, ReleaseTime, StoreError, Version};

/// One pin of every kind, in the order of their words.
fn every_pin() -> Vec<LayerPin> {
    let release = Release {
        version: Version::parse("1.0").expect("a version"),
        commit: String::new(),
        released_at: ReleaseTime::from_unix_seconds(0),
    };
    vec![
        LayerPin::Version(release),
        LayerPin::Commit(String::new()),
        LayerPin::Now,
    ]
}

/// Each pin's place in `every_pin`. The `match` names every variant, so a new one stops the
/// build of the tests until it has a place here, and the test below fails until `every_pin`
/// holds a pin at that place.
fn place_of(pin: &LayerPin) -> usize {
    match pin {
        LayerPin::Version(_) => 0,
        LayerPin::Commit(_) => 1,
        LayerPin::Now => 2,
    }
}

/// One clash state of every kind, in the order of their words.
fn every_state() -> Vec<PlanClashes> {
    let unread = LibraryError::Store(StoreError("unread".to_string()));
    vec![PlanClashes::Read(Vec::new()), PlanClashes::Unread(unread)]
}

/// As `place_of`, for the clash states.
fn place_of_state(state: &PlanClashes) -> usize {
    match state {
        PlanClashes::Read(_) => 0,
        PlanClashes::Unread(_) => 1,
    }
}

// catches: a pin whose word is missing from `pin_words`, or a word listed that no pin prints, so
// the list compared with the contract's `ClashPin` kinds and the web types differs from what a
// `clash` record can say.
#[test]
fn the_pin_words_are_the_names_of_every_pin_each_once() {
    let pins = every_pin();

    let places: Vec<usize> = pins.iter().map(place_of).collect();
    let names: Vec<&str> = pins.iter().map(LayerPin::name).collect();

    assert_eq!(places, Vec::from_iter(0..pins.len()));
    assert_eq!(names, pin_words());
}

// catches: `read` or `unread` missing from `clash_state_words`, or a word there no state
// prints, so a client compares the contract's tag with another list than the core's.
#[test]
fn the_clash_state_words_are_the_names_of_every_state_each_once() {
    let states = every_state();

    let places: Vec<usize> = states.iter().map(place_of_state).collect();
    let names: Vec<&str> = states.iter().map(PlanClashes::name).collect();

    assert_eq!(places, Vec::from_iter(0..states.len()));
    assert_eq!(names, clash_state_words());
}
