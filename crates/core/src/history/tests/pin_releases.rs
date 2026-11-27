//! A version pin checked against the library's releases now (REQ-010 §3, "a released version
//! never changes"): a release that names another commit, or none any more, is refused naming
//! the template and both commits; a commit pin is never looked up.

use super::pin_support::version_pin;
use crate::history::{check_version_pins, AppliedTemplate, PinError, RecordedPin, TemplatePin};
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::tests::version_support::version;

/// A library whose `coding` 2.0 was released at its second commit; returns its first commit
/// too.
fn released_at_second_commit() -> (MemoryLibrary, String) {
    let library = MemoryLibrary::new(MemoryStore::default());
    let first = library.commit();
    let library = library
        .with_commit(MemoryStore::default())
        .with_release("coding", "2.0", 100);
    (library, first)
}

fn coding(pin: TemplatePin) -> AppliedTemplate {
    AppliedTemplate {
        name: "coding".to_string(),
        source: "local".to_string(),
        pin,
    }
}

/// catches: a version pin whose release still names the recorded commit is refused, also when
/// the lock writes the id in capitals.
#[test]
fn a_version_pin_whose_release_names_its_commit_passes() {
    let (library, _) = released_at_second_commit();
    let recorded = library.commit().to_ascii_uppercase();

    let checked = check_version_pins(&library, &[coding(version_pin("2.0", &recorded))]);

    assert_eq!(checked, Ok(()));
}

/// catches: a release whose tag moved since the project recorded it is followed to the commit
/// it names now, so a released version changes under the project.
#[test]
fn a_version_pin_whose_release_names_another_commit_now_is_refused() {
    let (library, first) = released_at_second_commit();

    let error = check_version_pins(&library, &[coding(version_pin("2.0", &first))]).unwrap_err();

    let expected = PinError::Moved {
        pin: recorded("2.0", &first),
        named: library.commit(),
    };
    assert_eq!(error, expected);
    let message = error.to_string();
    assert!(
        message.contains("template `coding`") && message.contains(&first),
        "{message}"
    );
}

/// catches: a version pin whose release is gone is read as unreleased work or at the recorded
/// commit without a word.
#[test]
fn a_version_pin_whose_release_is_gone_is_refused() {
    let (library, first) = released_at_second_commit();

    let error = check_version_pins(&library, &[coding(version_pin("1.0", &first))]).unwrap_err();

    assert_eq!(error, PinError::Gone(recorded("1.0", &first)));
}

/// catches: a commit pin is looked up as a release, so a project pinned to a commit by 0.7 is
/// refused when its template was never released.
#[test]
fn a_commit_pin_is_not_looked_up() {
    let (library, first) = released_at_second_commit();
    let never_released = AppliedTemplate {
        name: "nix".to_string(),
        ..coding(TemplatePin::Commit(first))
    };

    assert_eq!(check_version_pins(&library, &[never_released]), Ok(()));
}

fn recorded(version_text: &str, commit: &str) -> RecordedPin {
    RecordedPin {
        template: "coding".to_string(),
        version: version(version_text),
        commit: commit.to_string(),
    }
}
