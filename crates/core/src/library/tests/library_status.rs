//! The library's status facts: which templates were never released, changed since their latest
//! version, or link a version that is not the latest (REQ-010 §2.5, f; acceptance "library
//! status warns").

mod older_links;
mod one_listing;
mod unreadable;
mod unversioned;

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{library_warnings, ChangeSinceLatest, Library, LibraryWarning, ReleaseStore};

const LINKS_CODING_2: &str = "[[entry]]\nlink = \"coding@2.0\"\n";
const FRAGMENT_ENTRY: &str = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n";

fn content(rule: &[u8]) -> MemoryStore {
    MemoryStore::default()
        .with_template("coding", FRAGMENT_ENTRY)
        .with_template("python", LINKS_CODING_2)
        .with_fragment_bytes("coding/rule.md", rule)
}

/// `coding` released at 2 and 3, `python` at 1 linking `coding@2`; then `coding`'s rule is
/// edited, and `draft` is a template never released.
fn library_after_edit() -> MemoryLibrary {
    MemoryLibrary::new(content(b"Rule.\n"))
        .with_release("coding", "2.0", 100)
        .with_release("python", "1.0", 100)
        .with_commit(content(b"Rule.\n"))
        .with_release("coding", "3.0", 200)
        .with_commit(content(b"Rule edited.\n").with_template("draft", FRAGMENT_ENTRY))
}

fn warnings(library: &MemoryLibrary) -> Vec<LibraryWarning> {
    let now = library
        .open_commit(&library.commit())
        .unwrap()
        .expect("the head");
    let handle = Library {
        store: now.library.as_ref(),
        releases: library,
    };
    library_warnings(handle).unwrap_or_else(|error| panic!("{error}"))
}

fn unreleased(template: &str) -> LibraryWarning {
    LibraryWarning::Unreleased {
        template: template.to_string(),
    }
}

// catches: a template changed since its latest version, a template never released or a link to
// an older version missing from the library's status (REQ-010 acceptance "library status
// warns"), or listed in another order than the templates' names.
#[test]
fn the_status_lists_unversioned_unreleased_and_older_linking_templates_in_name_order() {
    let library = library_after_edit();

    let warned = warnings(&library);

    let expected = [
        LibraryWarning::Unversioned {
            template: "coding".to_string(),
            latest: version("3.0"),
            change: ChangeSinceLatest::Edited,
        },
        unreleased("draft"),
        LibraryWarning::LinksOlder {
            template: "python".to_string(),
            linked: "coding".to_string(),
            links: version("2.0"),
            latest: version("3.0"),
        },
    ];
    assert_eq!(warned, expected);
}

// catches: a template unchanged since its release, or linking the latest version, warned about.
#[test]
fn a_released_template_that_has_not_changed_and_links_the_latest_is_not_warned_about() {
    let library = MemoryLibrary::new(content(b"Rule.\n"))
        .with_release("coding", "3.0", 100)
        .with_release("python", "1.0", 100);
    let linking_latest =
        content(b"Rule.\n").with_template("python", "[[entry]]\nlink = \"coding@3.0\"\n");
    let library = library
        .with_commit(linking_latest)
        .with_release("python", "2.0", 200);

    assert_eq!(warnings(&library), []);
}

// catches: a template named `team@2.0` read as `team`, so its releases are not found and it is
// reported as never released.
#[test]
fn a_template_whose_name_holds_an_at_sign_is_read_by_its_whole_name() {
    let store = MemoryStore::default()
        .with_template("team@2.0", FRAGMENT_ENTRY)
        .with_fragment_bytes("coding/rule.md", b"Rule.\n");
    let library = MemoryLibrary::new(store).with_release("team@2.0", "1.1", 100);

    assert_eq!(warnings(&library), []);
}

// catches: a link to a template never released, or to a version the library lacks, ending the
// status in an error instead of a fact about the linking template.
#[test]
fn links_a_release_cannot_follow_do_not_stop_the_status() {
    let linking = "[[entry]]\nlink = \"draft\"\n[[entry]]\nlink = \"coding@9.9\"\n";
    let store = content(b"Rule.\n")
        .with_template("draft", FRAGMENT_ENTRY)
        .with_template(
            "app",
            "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n",
        );
    let library = MemoryLibrary::new(store.clone())
        .with_release("app", "1.0", 100)
        .with_release("coding", "3.0", 100)
        .with_commit(store.with_template("app", linking));

    let warned = warnings(&library);

    assert_eq!(warned[0].name(), "unversioned");
    assert!(warned.iter().all(|warning| warning.name() != "links-older"));
}

// catches: a word of a library warning reworded, which every front end prints.
#[test]
fn the_warnings_have_their_fixed_words() {
    let words: Vec<_> = warnings(&library_after_edit())
        .iter()
        .map(LibraryWarning::name)
        .collect();

    assert_eq!(words, ["unversioned", "unreleased", "links-older"]);
}
