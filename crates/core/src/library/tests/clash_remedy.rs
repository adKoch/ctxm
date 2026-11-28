//! The clash warning's remedy (REQ-010 d): a release is named only when reading it in its
//! linker's place, wherever the project can change the link, leaves no layer of the older
//! version; it is looked up once per pair.

use std::cell::Cell;

use super::memory_library::MemoryLibrary;
use super::two_versions_support::{linking, names, TwoVersions};
use crate::library::{
    clashes, AllReleases, Clash, LibraryAtCommit, OpenCommitError, Release, ReleaseStore, Remedy,
    StoreError, TemplateReference,
};

fn clashes_of(library: &TwoVersions, templates: &[&str]) -> Vec<Clash> {
    clashes(library.library(), &names(templates)).unwrap()
}

fn reference(text: &str) -> TemplateReference {
    TemplateReference::parse(text).unwrap()
}

// catches: a remedy named for one of two linkers of the older version, so the warning says
// `python@1.1` would remove the clash while `rust@1.0` still brings `coding@2.0` in.
#[test]
fn no_remedy_is_named_when_another_template_links_the_older_version_too() {
    let library = TwoVersions::new()
        .with_release_of("rust", &linking(&["coding@2.0"]), "1.0")
        .with_template("game", &linking(&["python@1.0", "rust@1.0", "godot"]));

    let found = clashes_of(&library, &["game"]);

    assert!(!found.is_empty());
    assert!(found.iter().all(|clash| clash.removed_by.is_none()));
}

// catches: a release named as the remedy though another of its links still reaches the older
// version (`python@1.3` links `legacy@1.0`, which links `coding@2.0`).
#[test]
fn a_release_that_still_reaches_the_older_version_through_another_link_is_no_remedy() {
    let library = TwoVersions::new()
        .with_release_of("legacy", &linking(&["coding@2.0"]), "1.0")
        .with_release_of("python", &linking(&["coding@3.0", "legacy@1.0"]), "1.3")
        .with_template("game", &linking(&["python@1.0", "godot"]));

    let found = clashes_of(&library, &["game"]);

    let remedy = Remedy {
        release: reference("python@1.1"),
        links: reference("coding@3.0"),
    };
    assert_eq!(found[0].removed_by, Some(remedy));
}

// catches: a remedy named though the linker is reached a second time from inside a release
// (`tools@1.0` links `python@1.0`), which keeps bringing `coding@2.0` in when `game` moves on.
#[test]
fn no_remedy_is_named_when_a_release_also_links_the_older_versions_linker() {
    let library = TwoVersions::new()
        .with_release_of("tools", &linking(&["python@1.0"]), "1.0")
        .with_template("game", &linking(&["python@1.0", "tools@1.0", "godot"]));

    let found = clashes_of(&library, &["game"]);

    assert!(!found.is_empty());
    assert!(found.iter().all(|clash| clash.removed_by.is_none()));
}

// catches: a remedy named for a linker only a release links, which no change in the project can
// move to the newer release.
#[test]
fn no_remedy_is_named_for_a_linker_reached_only_from_inside_a_release() {
    let library = TwoVersions::new()
        .with_release_of("tools", &linking(&["python@1.0"]), "1.0")
        .with_template("game", &linking(&["tools@1.0", "godot"]));

    let found = clashes_of(&library, &["game"]);

    assert!(!found.is_empty());
    assert!(found.iter().all(|clash| clash.removed_by.is_none()));
}

// catches: the candidate tried in only one of the places the project links the linker from, so a
// true remedy is left out or a false one named.
#[test]
fn a_remedy_is_named_when_every_place_linking_the_linker_can_change() {
    let library = TwoVersions::new()
        .with_template("game", &linking(&["python@1.0", "godot"]))
        .with_template("other", &linking(&["python@1.0"]));

    let found = clashes_of(&library, &["game", "other"]);

    let remedy = Remedy {
        release: reference("python@1.1"),
        links: reference("coding@3.0"),
    };
    assert_eq!(found[0].removed_by, Some(remedy));
}

// catches: a template the caller lists as the library is now replaced by a release of the same
// name, so a remedy is named while the caller's own `python` still links `coding@2.0`.
#[test]
fn a_template_the_caller_lists_now_is_never_replaced_by_a_release() {
    let library = TwoVersions::new().with_template("game", &linking(&["python@1.0", "godot"]));

    let found = clashes_of(&library, &["python", "game"]);

    assert!(!found.is_empty());
    assert!(found.iter().all(|clash| clash.removed_by.is_none()));
}

// catches: the remedy looked up again for every entry two versions share, each lookup listing
// the linker's releases and opening every newer one through the port.
#[test]
fn the_remedy_of_two_versions_is_looked_up_once_however_many_entries_they_share() {
    let one_entry = sharing(&["extra/rule.md"]);
    let three_entries = sharing(&["extra/rule.md", "coding/new.md", "coding/rule.md"]);

    let looked_up = [listings_of_old(&one_entry), listings_of_old(&three_entries)];

    assert_eq!(looked_up[0], looked_up[1]);
}

/// A library where `doc@1.0` and `doc@2.0` write the fragments to targets of their own, `old`
/// was released at 1.0 linking `doc@1.0` and at 1.1 linking `doc@2.0`, and `game` links
/// `old@1.0` and `doc@2.0`.
fn sharing(fragments: &[&str]) -> TwoVersions {
    let writing = |(number, fragment): (usize, &&str)| {
        format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"DOC{number}.md\"\n")
    };
    let doc: String = fragments.iter().enumerate().map(writing).collect();
    TwoVersions::new()
        .with_release_of("doc", &doc, "1.0")
        .with_release_of("old", &linking(&["doc@1.0"]), "1.0")
        .with_release_of("doc", &doc, "2.0")
        .with_release_of("old", &linking(&["doc@2.0"]), "1.1")
        .with_template("game", &linking(&["old@1.0", "doc@2.0"]))
}

/// How often warning `game`'s clashes lists the releases of `old`.
fn listings_of_old(library: &TwoVersions) -> usize {
    let counting = Counting {
        past: &library.past,
        template: "old",
        listed: Cell::new(0),
    };
    let mut handle = library.library();
    handle.releases = &counting;
    let found = clashes(handle, &names(&["game"])).unwrap();
    assert!(found.iter().all(|clash| clash.removed_by.is_some()));
    counting.listed.get()
}

/// The versions port of a `MemoryLibrary`, counting the listings of one template's releases.
struct Counting<'l> {
    past: &'l MemoryLibrary,
    template: &'l str,
    listed: Cell<usize>,
}

impl ReleaseStore for Counting<'_> {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        if template == self.template {
            self.listed.set(self.listed.get() + 1);
        }
        self.past.list_releases(template)
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        self.past.list_all_releases()
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        self.past.open_commit(commit)
    }
}
