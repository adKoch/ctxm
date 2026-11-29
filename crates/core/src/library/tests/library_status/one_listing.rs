//! The status reads the store's releases once, whatever the number of templates and links: a
//! store walks all its releases for each listing (the git adapter: every tag).

use super::super::counted_listings::CountedListings;
use super::{content, unreleased, version, MemoryLibrary, FRAGMENT_ENTRY};
use crate::library::{
    library_warnings, AllReleases, ChangeSinceLatest, Library, LibraryAtCommit, LibraryError,
    LibraryWarning, OpenCommitError, Release, ReleaseStore, StoreError,
};

const LINKS_CODING: &str = "[[entry]]\nlink = \"coding\"\n";

/// Every kind of question the status asks about releases: `coding` released twice, `python`
/// released and now linking `coding` without a version, and `game`, never released, linking
/// the older version of `gone`, a template the library no longer holds.
fn library() -> MemoryLibrary {
    let now = content(b"Rule.\n")
        .with_template("python", LINKS_CODING)
        .with_template("game", "[[entry]]\nlink = \"gone@1.0\"\n");
    MemoryLibrary::new(content(b"Rule.\n").with_template("gone", FRAGMENT_ENTRY))
        .with_release("coding", "2.0", 100)
        .with_release("python", "1.0", 100)
        .with_release("gone", "1.0", 100)
        .with_release("gone", "1.1", 150)
        .with_commit(now)
        .with_release("coding", "3.0", 200)
}

fn expected() -> [LibraryWarning; 3] {
    [
        unreleased("game"),
        LibraryWarning::LinksOlder {
            template: "game".to_string(),
            linked: "gone".to_string(),
            links: version("1.0"),
            latest: version("1.1"),
        },
        LibraryWarning::Unversioned {
            template: "python".to_string(),
            latest: version("1.0"),
            change: ChangeSinceLatest::NewerLinks,
        },
    ]
}

// catches: the status listing a store's releases once per template, per link without a version
// or per linked template again, so its time grows with the templates times the tags (5 s at
// 3000 tags), or the one listing answering another warning than the listings one by one did.
#[test]
fn the_status_lists_the_stores_releases_once_for_all_its_warnings() {
    let library = library();
    let counted = CountedListings::of(&library);
    let now = library.open_commit(&library.commit()).unwrap().unwrap();
    let handle = Library {
        store: now.library.as_ref(),
        releases: &counted,
    };

    let warned = library_warnings(handle).unwrap();

    assert_eq!(counted.listings(), (0, 1));
    assert_eq!(warned, expected());
}

/// The versions port of a `MemoryLibrary` whose one listing of every template is as given.
struct ListedAs<'l> {
    past: &'l MemoryLibrary,
    listed: Result<AllReleases, StoreError>,
}

impl ReleaseStore for ListedAs<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.past.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.listed.clone()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.past.open_commit(commit)
    }
}

fn status_ended_by(listed: Result<AllReleases, StoreError>) -> LibraryError {
    let library = library();
    let store = ListedAs {
        past: &library,
        listed,
    };
    let now = library.open_commit(&library.commit()).unwrap().unwrap();
    let handle = Library {
        store: now.library.as_ref(),
        releases: &store,
    };
    library_warnings(handle).expect_err("the status is ended")
}

// catches: a store that cannot list its releases at all swallowed by the status, or listed as an
// unreadable template.
#[test]
fn a_store_that_cannot_list_its_releases_ends_the_status_with_its_words() {
    let failure = StoreError("the tags cannot be listed".to_string());

    let ended = status_ended_by(Err(failure.clone()));

    assert_eq!(ended, LibraryError::Store(failure));
}

// catches: one template's unreadable release lost in the one listing, or ending the status with
// another template's words.
#[test]
fn a_templates_own_unreadable_release_ends_the_status_with_its_words() {
    let failure = StoreError("`python@1.0` cannot be read".to_string());
    let library = library();
    let mut listed = AllReleases::default();
    for release in library.list_releases("coding").unwrap() {
        listed.add("coding", Ok(release));
    }
    listed.add("python", Err(failure.clone()));

    let ended = status_ended_by(Ok(listed));

    assert_eq!(ended, LibraryError::Store(failure));
}
