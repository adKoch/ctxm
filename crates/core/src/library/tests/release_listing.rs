//! A template's releases through the versions port: the order of the list, the latest, the
//! library read at a version or a commit, and which names the store is asked for (REQ-010
//! A1.2, A1.4, §3).

use std::cell::RefCell;

use super::memory_library::{MemoryLibrary, SHARED_PREFIX};
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    open_version, LibraryAtCommit, OpenCommitError, Release, ReleaseStore, Releases, StoreError,
    TemplateReference,
};

fn listed(releases: &Releases) -> Vec<String> {
    let versions = releases.latest_first().iter();
    versions
        .map(|release| release.version.to_string())
        .collect()
}

fn holding_coding(text: &str) -> MemoryStore {
    MemoryStore::default().with_template("coding", text)
}

fn reference(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

/// The text of `coding` in the library as it was at that version.
fn coding_at(library: &MemoryLibrary, version_text: &str) -> Option<String> {
    let at = TemplateReference::at("coding", version(version_text)).unwrap();
    let opened = open_version(library, &at).unwrap();
    opened.map(|at_version| at_version.read_template("coding").unwrap().unwrap())
}

/// The text of `coding` in the library as it is now.
fn coding_now(library: &MemoryLibrary) -> Option<String> {
    let now = library.open_commit(&library.commit()).unwrap().unwrap();
    now.library.read_template("coding").unwrap()
}

/// The full id `open_commit` reports for the text, or `None` when it opens no commit.
fn opened_id(library: &MemoryLibrary, commit: &str) -> Option<String> {
    let opened = library.open_commit(commit).unwrap();
    opened.map(|at_commit| at_commit.commit)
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

    let releases = Releases::read(&library, &reference("coding")).unwrap();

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

    let error = open_version(&library, &reference("coding@2.0")).err();

    let message = error.expect("an error, not a library").to_string();
    assert!(message.contains("`coding@2.0` was released at the commit"));
    assert_eq!(message.lines().count(), 1);
}

// catches: an abbreviated commit pin that the double finds no commit for while `open_at`
// opens it, a guess among the commits an abbreviation fits, or an opened commit whose full id
// a lock cannot learn.
#[test]
fn a_commit_is_opened_by_its_id_or_an_abbreviation_that_fits_it_alone() {
    let library = MemoryLibrary::new(holding_coding("")).with_commit(holding_coding("# later\n"));
    let full = library.commit();

    assert_eq!(opened_id(&library, &full).as_ref(), Some(&full));
    assert_eq!(opened_id(&library, &full[..7]).as_ref(), Some(&full));
    let upper = full[..7].to_ascii_uppercase();
    assert_eq!(opened_id(&library, &upper).as_ref(), Some(&full));
    assert!(library.open_commit(SHARED_PREFIX).is_err());
    for not_an_id in [&full[..3], "HEAD", "coding@2.0", "main"] {
        assert_eq!(opened_id(&library, not_an_id), None, "{not_an_id}");
    }
}

/// A store that records each name it is asked for.
#[derive(Default)]
struct AskedNames(RefCell<Vec<String>>);

impl ReleaseStore for AskedNames {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.0.borrow_mut().push(template.to_string());
        Ok(Vec::new())
    }

    fn open_commit(&self, _: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        Ok(None)
    }
}

// catches: a template name reaching the versions port unchecked (a line break or an escape
// sequence the adapter builds a tag name from), or with the version still on it.
#[test]
fn the_store_is_asked_only_for_the_checked_name_of_a_reference() {
    let store = AskedNames::default();

    assert!(TemplateReference::parse("a\nb\u{1b}[31m@2.0").is_err());
    Releases::read(&store, &reference("group/inner@2.0")).unwrap();
    open_version(&store, &reference("team@2.0@1.1")).unwrap();
    open_version(&store, &reference("coding")).unwrap();

    assert_eq!(*store.0.borrow(), ["group/inner", "team@2.0"]);
}

// catches: an abbreviation that fits several commits answered as a failure of the store, so a
// caller cannot tell the owner to give more digits.
#[test]
fn an_abbreviation_that_fits_several_commits_is_refused_as_ambiguous() {
    let library = MemoryLibrary::new(holding_coding("")).with_commit(holding_coding("# later\n"));

    let refused = library.open_commit(SHARED_PREFIX).err();

    let expected = OpenCommitError::Ambiguous {
        commit: SHARED_PREFIX.to_string(),
    };
    assert_eq!(refused, Some(expected));
}
