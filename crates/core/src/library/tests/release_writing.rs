//! Storing a release through the versions port's write side, on the in-memory library: a
//! release moves the library on, and a refused one leaves nothing (REQ-010 §3).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::refused_leaving_history;
use super::version_support::version;
use crate::library::{LeftBehind, NameRefusal, NewRelease, ReleaseError, TemplateName, WriteError};

const WRITTEN: &str = "[[entry]]\nlink = \"coding\"\n";
const RELEASED: &str = "[[entry]]\nlink = \"coding@2.0\"\n";

/// `python` linking `coding` without a version, and `coding` released as 2.0.
fn library() -> MemoryLibrary {
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("python", WRITTEN);
    MemoryLibrary::new(content).with_release("coding", "2.0", 100)
}

/// A release of the template with its link written as a version, planned on the library as it
/// is.
fn release_of(template: &str, version_text: &str, library: &MemoryLibrary) -> NewRelease {
    NewRelease {
        template: TemplateName::parse(template).unwrap(),
        version: version(version_text),
        manifest: RELEASED.to_string(),
        read_at: library.commit(),
    }
}

fn stale() -> ReleaseError {
    ReleaseError::Write(WriteError::Stale {
        read_at: "a".to_string(),
        current: "b".to_string(),
    })
}

/// A release of `coding` as 3.0, for what a store answers when it stops.
fn coding_3_0() -> NewRelease {
    release_of("coding", "3.0", &library())
}

// catches: a release that fails after the library made its commit and marked it, kept: the
// commit stays in the history, so the failed write is not taken back.
#[test]
fn a_release_whose_write_fails_leaves_the_library_as_it_was() {
    let failed = ReleaseError::Write(WriteError::Failed("the disk is full".to_string()));
    let broken = library().with_failing_write(failed.clone());

    let failure = refused_leaving_history(&broken, &release_of("python", "1.0", &broken));

    assert_eq!(failure, failed);
}

// catches: a release left half undone reported as "nothing was written", or without the tag and
// the file left behind, so the version can never be released again and nobody is told why.
#[test]
fn an_unfinished_release_names_what_it_left_and_never_says_nothing_was_written() {
    let left = LeftBehind {
        tag: Some("coding@3.0".to_string()),
        file: Some("local/templates/coding/template.toml".to_string()),
    };

    let message = ReleaseError::stopped(&coding_3_0(), stale(), left).to_string();

    assert!(!message.contains("nothing was written"), "{message}");
    assert!(
        message.contains("the tag `coding@3.0` is left"),
        "{message}"
    );
    assert!(message.contains("git tag -d"), "{message}");
    assert!(
        message.contains("`local/templates/coding/template.toml`"),
        "{message}"
    );
    assert!(message.contains("changed since it was read"), "{message}");
}

// catches: a tag that is no release in the way of a release's name refused without naming it,
// or named as another release.
#[test]
fn a_name_beside_a_tag_that_is_no_release_is_refused_naming_that_tag() {
    let reason = NameRefusal::BesideTag {
        tag: "python@1.0/notes".to_string(),
    };
    let library = library().with_unusable_name("python", reason.clone());

    let refused = refused_leaving_history(&library, &release_of("python", "1.0", &library));

    let expected = ReleaseError::UnusableName {
        template: "python".to_string(),
        version: version("1.0"),
        reason: Box::new(reason),
    };
    assert_eq!(refused, expected);
    assert!(
        refused
            .to_string()
            .contains("beside the tag `python@1.0/notes`"),
        "{refused}"
    );
}

// catches: a stop that left nothing answered as unfinished, naming no tag and no file, or an
// unfinished release whose cause is another unfinished release, printed as "the library refused
// it" with the first cause lost.
#[test]
fn a_stopped_release_is_unfinished_only_when_something_is_left_and_keeps_its_first_cause() {
    let tag_left = || LeftBehind {
        tag: Some("coding@3.0".to_string()),
        file: None,
    };

    let nothing_left = ReleaseError::stopped(&coding_3_0(), stale(), LeftBehind::default());
    let once = ReleaseError::stopped(&coding_3_0(), stale(), tag_left());
    let twice = ReleaseError::stopped(&coding_3_0(), once.clone(), tag_left());

    assert_eq!(nothing_left, stale());
    assert_eq!(twice, once);
    assert!(
        twice.to_string().contains("changed since it was read"),
        "{twice}"
    );
}

// catches: what an earlier unfinished release left dropped when a later stop is told over it,
// so the file the first stop left is no longer named.
#[test]
fn an_unfinished_release_stopped_again_names_what_both_stops_left() {
    let file_left = LeftBehind {
        tag: None,
        file: Some("local/templates/coding/template.toml".to_string()),
    };
    let tag_left = LeftBehind {
        tag: Some("coding@3.0".to_string()),
        file: None,
    };

    let first = ReleaseError::stopped(&coding_3_0(), stale(), file_left);
    let again = ReleaseError::stopped(&coding_3_0(), first, tag_left).to_string();

    assert!(again.contains("the tag `coding@3.0` is left"), "{again}");
    assert!(
        again.contains("`local/templates/coding/template.toml`"),
        "{again}"
    );
}
