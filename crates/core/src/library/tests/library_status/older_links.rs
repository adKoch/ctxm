//! Links to older versions: listed in version order, each once, and found for a linked
//! template the library no longer holds.

use super::{content, version, warnings, MemoryLibrary, MemoryStore, LINKS_CODING_2};
use crate::library::LibraryWarning;

/// `coding` released at each of `versions`, oldest first, and `python` at 1.0 with `links`.
fn python_linking(links: &str, versions: &[&str]) -> MemoryLibrary {
    let store = content(b"Rule.\n").with_template("python", links);
    let released = versions
        .iter()
        .zip(1..)
        .fold(MemoryLibrary::new(store), |library, (released, second)| {
            library.with_release("coding", released, second)
        });
    released.with_release("python", "1.0", 100)
}

fn links_older(links: &str) -> LibraryWarning {
    LibraryWarning::LinksOlder {
        template: "python".to_string(),
        linked: "coding".to_string(),
        links: version(links),
        latest: version("3.0"),
    }
}

// catches: two older versions of one template listed out of version order.
#[test]
fn two_older_versions_of_one_template_are_listed_the_nearer_the_latest_first() {
    let links = "[[entry]]\nlink = \"coding@2.0\"\n[[entry]]\nlink = \"coding@2.1\"\n";
    let library = python_linking(links, &["2.0", "2.1", "3.0"]);

    assert_eq!(warnings(&library), [links_older("2.1"), links_older("2.0")]);
}

// catches: the same older version, linked twice by one template, listed twice.
#[test]
fn the_same_older_version_linked_twice_is_listed_once() {
    let links = format!("{LINKS_CODING_2}{LINKS_CODING_2}");
    let library = python_linking(&links, &["2.0", "3.0"]);

    assert_eq!(warnings(&library), [links_older("2.0")]);
}

// catches: a link to an older version of a template released and then removed from the library
// left out of the status, though it still flattens from the release.
#[test]
fn a_link_to_an_older_version_of_a_removed_template_is_listed() {
    let without_coding = MemoryStore::default().with_template("python", LINKS_CODING_2);
    let library = python_linking(LINKS_CODING_2, &["2.0", "3.0"]).with_commit(without_coding);

    assert_eq!(warnings(&library), [links_older("2.0")]);
}
