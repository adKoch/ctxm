//! The status reads the store's releases once, whatever the number of templates and links: a
//! store walks all its releases for each listing (the git adapter: every tag).

use std::cell::Cell;

use super::{content, unreleased, version, MemoryLibrary, FRAGMENT_ENTRY};
use crate::library::{
    library_warnings, AllReleases, ChangeSinceLatest, Library, LibraryAtCommit, LibraryWarning,
    OpenCommitError, Release, ReleaseStore, StoreError,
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

/// The versions port of a `MemoryLibrary`, counting how it is asked for releases.
struct CountedListings<'l> {
    past: &'l MemoryLibrary,
    of_one_template: Cell<usize>,
    of_every_template: Cell<usize>,
}

impl ReleaseStore for CountedListings<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.of_one_template.set(self.of_one_template.get() + 1);
        self.past.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.of_every_template.set(self.of_every_template.get() + 1);
        self.past.list_all_releases()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.past.open_commit(commit)
    }
}

// catches: the status listing a store's releases once per template, per link without a version
// or per linked template again, so its time grows with the templates times the tags (5 s at
// 3000 tags), or the one listing answering another warning than the listings one by one did.
#[test]
fn the_status_lists_the_stores_releases_once_for_all_its_warnings() {
    let library = library();
    let counted = CountedListings {
        past: &library,
        of_one_template: Cell::new(0),
        of_every_template: Cell::new(0),
    };
    let now = library.open_commit(&library.commit()).unwrap().unwrap();
    let handle = Library {
        store: now.library.as_ref(),
        releases: &counted,
    };

    let warned = library_warnings(handle).unwrap();

    let listings = (
        counted.of_one_template.get(),
        counted.of_every_template.get(),
    );
    assert_eq!(listings, (0, 1));
    assert_eq!(warned, expected());
}
