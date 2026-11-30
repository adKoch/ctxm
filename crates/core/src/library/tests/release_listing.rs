//! A template's releases through the versions port: the order of the list, the latest, the
//! library read at a version, and which names the store is asked for (REQ-010 A1.2, §3). What
//! the port itself answers, a commit opened by its id included (A1.4), is in the contract cases
//! both sides run (`release_store_contract.rs`).

use std::cell::RefCell;

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    open_release, open_version, AllReleases, LibraryAtCommit, OpenCommitError, Release,
    ReleaseStore, Releases, StoreError, TemplateName, TemplateReference,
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

fn name(text: &str) -> TemplateName {
    TemplateName::parse(text).unwrap_or_else(|error| panic!("{error}"))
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

// catches: a template's versions listed as the store names them, not by number and then by
// release time, so another version than the owner's is taken for the latest.
#[test]
fn the_releases_a_store_lists_are_read_in_the_owners_order() {
    let library = MemoryLibrary::new(MemoryStore::default())
        .with_release("coding", "2.1-a", 100)
        .with_release("coding", "2.1-b", 200)
        .with_release("coding", "2.0", 300)
        .with_release("nix", "9.0", 400);

    let releases = Releases::of_template(&library, &name("coding")).unwrap();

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

// catches: a release whose commit is gone, opened directly from the release a listing gave,
// answered without the version and the commit its words name, or as the library as it is now.
#[test]
fn opening_a_listed_release_whose_commit_is_lost_names_the_version_and_the_commit() {
    let library = MemoryLibrary::new(holding_coding("")).with_lost_release("coding", "2.0");
    let at = reference("coding@2.0");
    let release = library.list_releases("coding").unwrap().remove(0);

    let error = open_release(&library, &at, &release).err();

    let expected = format!(
        "`coding@2.0` was released at the commit `{}`, which the library no longer holds; restore \
         that commit from a copy of the library, since a released version is read only there",
        "f".repeat(40)
    );
    assert_eq!(error, Some(StoreError(expected)));
}

/// A store that records each name it is asked for.
#[derive(Default)]
struct AskedNames(RefCell<Vec<String>>);

impl ReleaseStore for AskedNames {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.0.borrow_mut().push(template.to_string());
        Ok(Vec::new())
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        Ok(AllReleases::default())
    }

    fn open_commit(&self, _: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        Ok(None)
    }
}

// catches: a template name reaching the versions port unchecked (a line break or an escape
// sequence the adapter builds a tag name from), or with the version still on it.
#[test]
fn the_store_is_asked_only_for_the_checked_name_of_a_name_or_a_reference() {
    let store = AskedNames::default();

    assert!(TemplateReference::parse("a\nb\u{1b}[31m@2.0").is_err());
    Releases::of_template(&store, &name("group/inner")).unwrap();
    open_version(&store, &reference("team@2.0@1.1")).unwrap();
    open_version(&store, &reference("coding")).unwrap();

    assert_eq!(*store.0.borrow(), ["group/inner", "team@2.0"]);
}

// catches: `of_template` reading a name that holds `@` as a reference and asking the store for
// the part before it, so `team@2.0` lists the releases of `team` (4Kd inspection r1, nit 7).
#[test]
fn a_name_holding_an_at_is_asked_for_as_a_whole() {
    let store = AskedNames::default();

    Releases::of_template(&store, &name("team@2.0")).unwrap();

    assert_eq!(*store.0.borrow(), ["team@2.0"]);
}
