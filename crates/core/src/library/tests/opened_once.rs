//! A reader opens each state of the library once, however many entries it reads from it: a
//! release's commit is a walk of a tree, and a template brings many entries.

use std::cell::Cell;

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::apply::fragments;
use crate::library::{
    compose_copy, flatten, AllReleases, CopyRequest, Library, LibraryAtCommit, OpenCommitError,
    Release, ReleaseStore, StoreError,
};

const CODING: &str = "[[entry]]\nfragment = \"a.md\"\ntarget = \"A.md\"\n\n\
                      [[entry]]\nfragment = \"b.md\"\ntarget = \"B.md\"\n";

/// The versions port of a `MemoryLibrary`, counting the commits it opens.
struct CountedOpens<'l> {
    past: &'l MemoryLibrary,
    opened: Cell<usize>,
}

impl ReleaseStore for CountedOpens<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        self.past.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.past.list_all_releases()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.opened.set(self.opened.get() + 1);
        self.past.open_commit(commit)
    }
}

/// `coding@2.0`, two fragments, released; `game` now links it.
fn coding_released() -> MemoryLibrary {
    let released = MemoryStore::default()
        .with_template("coding", CODING)
        .with_fragment_bytes("a.md", b"A.\n")
        .with_fragment_bytes("b.md", b"B.\n");
    MemoryLibrary::new(released).with_release("coding", "2.0", 100)
}

fn game_now() -> MemoryStore {
    MemoryStore::default().with_template("game", "[[entry]]\nlink = \"coding@2.0\"\n")
}

fn counted(past: &MemoryLibrary) -> CountedOpens<'_> {
    CountedOpens {
        past,
        opened: Cell::new(0),
    }
}

// catches: a release's commit opened again for every entry it brings, so reading a template of
// many entries from a release costs a tree walk each.
#[test]
fn the_entries_of_one_release_are_read_from_one_opening_of_it() {
    let (past, now) = (coding_released(), game_now());
    let counted = counted(&past);
    let library = Library {
        store: &now,
        releases: &counted,
    };
    let flattened = flatten(library, "game").unwrap();
    counted.opened.set(0);

    let read = fragments::read(library, &flattened.entries).unwrap();

    assert_eq!((read.len(), counted.opened.get()), (2, 1));
}

// catches: a copy opening a release's commit again for every fragment it copies from it.
#[test]
fn a_copy_reads_the_fragments_of_one_release_from_one_opening_of_it() {
    let (past, now) = (coding_released(), game_now());
    let counted = counted(&past);
    let library = Library {
        store: &now,
        releases: &counted,
    };
    flatten(library, "game").unwrap();
    let by_flattening = counted.opened.replace(0);
    let request = CopyRequest {
        name: "copied".to_string(),
        sources: vec!["game".to_string()],
        commit: past.commit(),
    };

    let plan = compose_copy(library, &request).unwrap();

    assert_eq!(plan.fragments.len(), 2, "{plan:?}");
    assert_eq!(counted.opened.get(), by_flattening + 1);
}
