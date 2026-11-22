//! Storing a release through the versions port's write side, on the in-memory library: a
//! release moves the library on, and a refused one leaves nothing (REQ-010 §3).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{NewRelease, ReleaseError, ReleaseWriter, WriteError};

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
        template: template.to_string(),
        version: version(version_text),
        manifest: RELEASED.to_string(),
        read_at: library.commit(),
    }
}

/// The error of a release that must be refused, once it is checked that the refusal left the
/// library as it was.
fn refused_leaving_history(library: &MemoryLibrary, release: &NewRelease) -> ReleaseError {
    let before = library.history();
    let error = library.store_release(release).expect_err("a refusal");
    assert_eq!(library.history(), before, "after: {error}");
    error
}

fn is_stale(error: &ReleaseError) -> bool {
    matches!(error, ReleaseError::Write(WriteError::Stale { .. }))
}

// catches: a release whose text equals the stored one leaving the library's identifier where
// it was, so a plan made before it is stored unrefused: a link written as the version that was
// the latest then, or a second version reviewed against the first's predecessor.
#[test]
fn a_release_that_changes_no_file_still_makes_every_plan_from_before_it_stale() {
    let library = library();
    let python = release_of("python", "1.0", &library);
    let coding_later = release_of("coding", "2.2", &library);
    let unchanged = NewRelease {
        manifest: String::new(),
        ..release_of("coding", "2.1", &library)
    };

    let stored = library.store_release(&unchanged).unwrap();

    assert_ne!(stored.commit, unchanged.read_at);
    assert!(is_stale(&refused_leaving_history(&library, &python)));
    assert!(is_stale(&refused_leaving_history(&library, &coding_later)));
}

// catches: a refused release that leaves something behind: a released version moved to
// another commit, the released text stored without its version, a stale plan written, a
// commit kept from a write that failed after making it.
#[test]
fn a_refused_release_changes_nothing() {
    let failed = ReleaseError::Write(WriteError::Failed("the disk is full".to_string()));
    let broken = library().with_failing_write(failed.clone());
    let moved_on = library().with_commit(MemoryStore::default().with_template("python", ""));
    let planned_before = NewRelease {
        read_at: library().commit(),
        ..release_of("python", "1.0", &moved_on)
    };

    let existing = refused_leaving_history(&library(), &release_of("coding", "2.0", &library()));
    let unknown = refused_leaving_history(&library(), &release_of("rust", "1.0", &library()));
    let stale = refused_leaving_history(&moved_on, &planned_before);
    let failure = refused_leaving_history(&broken, &release_of("python", "1.0", &broken));

    let already_released = ReleaseError::AlreadyReleased {
        template: "coding".to_string(),
        version: version("2.0"),
    };
    assert_eq!(existing, already_released);
    let no_template = WriteError::UnknownTemplate("rust".to_string());
    assert_eq!(unknown, ReleaseError::Write(no_template));
    assert!(is_stale(&stale));
    assert_eq!(failure, failed);
}
