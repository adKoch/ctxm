//! A template's releases through the versions port: the order of the list, the latest, and the
//! library read at a version (REQ-010 A1.2, §3).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{open_version, ReleaseStore, Releases};

fn listed(releases: &Releases) -> Vec<String> {
    let versions = releases.latest_first().iter();
    versions
        .map(|release| release.version.to_string())
        .collect()
}

fn holding_coding(text: &str) -> MemoryStore {
    MemoryStore::default().with_template("coding", text)
}

/// The text of `coding` in the library as it was at that version.
fn coding_at(library: &MemoryLibrary, version_text: &str) -> Option<String> {
    let opened = open_version(library, "coding", &version(version_text)).unwrap();
    opened.map(|at_version| at_version.read_template("coding").unwrap().unwrap())
}

/// The text of `coding` in the library as it is now.
fn coding_now(library: &MemoryLibrary) -> Option<String> {
    let now = library.open_commit(&library.commit()).unwrap().unwrap();
    now.read_template("coding").unwrap()
}

// catches: a template's versions listed as the store names them, not by number and then by
// release time, so another version than the owner's is taken for the latest.
#[test]
fn the_releases_a_store_lists_are_read_in_the_owners_order() {
    let library = MemoryLibrary::new(MemoryStore::default())
        .with_release("coding", "2.1-a", 100)
        .with_release("coding", "2.1-b", 200)
        .with_release("coding", "2.0", 300)
        .with_release("nix", "9.0", 400);

    let releases = Releases::read(&library, "coding").unwrap();

    assert_eq!(listed(&releases), ["2.1-b", "2.1-a", "2.0"]);
    let latest = releases.latest().map(|release| &release.version);
    assert_eq!(latest, Some(&version("2.1-b")));
}

// catches: a released version read from the library as it is now, so a version changes when
// its template is edited after the release.
#[test]
fn a_version_is_read_as_the_library_was_at_its_release() {
    let library = MemoryLibrary::new(holding_coding("# as released\n"))
        .with_release("coding", "2.0", 100)
        .with_commit(holding_coding("# edited since\n"));

    let released = coding_at(&library, "2.0");

    assert_eq!(released.as_deref(), Some("# as released\n"));
    assert_eq!(coding_now(&library).as_deref(), Some("# edited since\n"));
}

// catches: a version found by its numbers alone, so `2.1.0` reads the release `2.1`, which is
// another version with a tag of its own.
#[test]
fn a_version_is_found_only_as_it_was_written() {
    let library = MemoryLibrary::new(holding_coding("")).with_release("coding", "2.1", 100);

    assert!(coding_at(&library, "2.1").is_some());
    assert_eq!(coding_at(&library, "2.1.0"), None);
    assert_eq!(coding_at(&library, "2.1-a"), None);
}

// catches: a release whose commit is gone read as a version that does not exist, or as the
// library as it is now.
#[test]
fn a_release_whose_commit_the_library_lost_is_an_error_of_the_store() {
    let library = MemoryLibrary::new(holding_coding("")).with_lost_release("coding", "2.0");

    let error = open_version(&library, "coding", &version("2.0")).err();

    let message = error.expect("an error, not a library").to_string();
    assert!(message.contains("`coding@2.0` was released at the commit"));
    assert_eq!(message.lines().count(), 1);
}
