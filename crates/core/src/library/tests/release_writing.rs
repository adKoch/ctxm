//! Storing a release through the versions port's write side, on the in-memory library: what a
//! stored release leaves, and that a refused one leaves nothing (REQ-010 §3).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    open_version, NewRelease, ReleaseError, ReleaseTime, ReleaseWriter, Releases, WriteError,
};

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

/// Why the release was refused, having checked that the refusal left the library as it was.
fn refusal(library: &MemoryLibrary, release: &NewRelease) -> ReleaseError {
    let before = library.history();
    let error = library.store_release(release).expect_err("a refusal");
    assert_eq!(library.history(), before, "after: {error}");
    error
}

// catches: a release stored in two halves that do not meet: the read side lists no such
// version, or lists it at a commit that holds the text from before the release.
#[test]
fn a_stored_release_is_listed_at_the_commit_that_holds_the_released_text() {
    let library = library().with_clock_at(500);

    let stored = library
        .store_release(&release_of("python", "1.0", &library))
        .unwrap();

    let releases = Releases::read(&library, "python").unwrap();
    assert_eq!(releases.latest(), Some(&stored));
    assert_eq!(stored.released_at, ReleaseTime::from_unix_seconds(500));
    let at_release = open_version(&library, "python", &version("1.0")).unwrap();
    let text = at_release.unwrap().read_template("python").unwrap();
    assert_eq!(text.as_deref(), Some(RELEASED));
}

// catches: a refused release that leaves something behind: a released version moved to
// another commit, the released text stored without its version, a stale plan written.
#[test]
fn a_refused_release_changes_nothing() {
    let failed = ReleaseError::Write(WriteError::Failed("the disk is full".to_string()));
    let broken = library().with_failing_write(failed.clone());
    let moved_on = library().with_commit(MemoryStore::default().with_template("python", ""));
    let planned_before = NewRelease {
        read_at: library().commit(),
        ..release_of("python", "1.0", &moved_on)
    };

    let existing = refusal(&library(), &release_of("coding", "2.0", &library()));
    let unknown = refusal(&library(), &release_of("rust", "1.0", &library()));
    let stale = refusal(&moved_on, &planned_before);
    let failure = refusal(&broken, &release_of("python", "1.0", &broken));

    let already_released = ReleaseError::AlreadyReleased {
        template: "coding".to_string(),
        version: version("2.0"),
    };
    assert_eq!(existing, already_released);
    let no_template = WriteError::UnknownTemplate("rust".to_string());
    assert_eq!(unknown, ReleaseError::Write(no_template));
    assert!(matches!(
        stale,
        ReleaseError::Write(WriteError::Stale { .. })
    ));
    assert_eq!(failure, failed);
}
