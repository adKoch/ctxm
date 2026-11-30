//! A template that links another without a version is unversioned only once releasing it would
//! write a newer version of that link (main's decision 1 on 3F), and says so.

use super::{content, unreleased, version, warnings, MemoryLibrary, MemoryStore};
use crate::library::{ChangeSinceLatest, LibraryWarning};

const LINKS_CODING: &str = "[[entry]]\nlink = \"coding\"\n";
const LINKS_GHOST: &str = "[[entry]]\nlink = \"ghost\"\n";

/// `coding` and `python` released while `coding@2.0` is the latest: the release holds the link
/// as `template release` writes it, `coding@2.0`; the library links `coding` without a version.
fn released_at_coding_2() -> MemoryLibrary {
    MemoryLibrary::new(content(b"Rule.\n"))
        .with_release("coding", "2.0", 100)
        .with_release("python", "1.0", 100)
        .with_commit(content(b"Rule.\n").with_template("python", LINKS_CODING))
}

fn python_unversioned(change: ChangeSinceLatest) -> LibraryWarning {
    LibraryWarning::Unversioned {
        template: "python".to_string(),
        latest: version("1.0"),
        change,
    }
}

// catches: a link without a version compared as written, so a template whose release wrote it
// as the latest version is unversioned for ever.
#[test]
fn a_link_without_a_version_to_the_latest_is_no_change() {
    let library = released_at_coding_2();

    assert_eq!(warnings(&library), []);
}

// catches: a link without a version left at the version its release wrote, so the linked
// template's newer release never makes the linking template unversioned.
#[test]
fn a_newer_release_of_the_linked_template_makes_the_link_a_change() {
    let library = released_at_coding_2().with_release("coding", "3.0", 200);

    let expected = [python_unversioned(ChangeSinceLatest::NewerLinks)];
    assert_eq!(warnings(&library), expected);
}

// catches: an owner's edit reported as only the links moving, because a link also moved.
#[test]
fn an_edit_beside_a_moved_link_is_reported_as_an_edit() {
    let commented = format!("# Follows the latest coding.\n{LINKS_CODING}");
    let library = released_at_coding_2()
        .with_release("coding", "3.0", 200)
        .with_commit(content(b"Rule.\n").with_template("python", &commented));

    let warned = warnings(&library);

    assert_eq!(warned, [python_unversioned(ChangeSinceLatest::Edited)]);
}

// catches: the line of a template whose links alone moved not saying why, when its owner
// changed nothing.
#[test]
fn the_line_of_a_template_whose_links_alone_moved_says_why() {
    let line = python_unversioned(ChangeSinceLatest::NewerLinks).to_string();

    assert_eq!(
        line,
        "`python` has changes since `python@1.0`: its links would be released at newer versions"
    );
}

// catches: a link the release left without a version too (to a template the library never held)
// reported as an edit, so a template whose owner changed nothing is "edited" for ever.
#[test]
fn a_link_the_release_left_without_a_version_is_no_edit() {
    let links =
        |coding: &str| format!("[[entry]]\nlink = \"{coding}\"\n\n[[entry]]\nlink = \"ghost\"\n");
    let library = MemoryLibrary::new(content(b"Rule.\n"))
        .with_release("coding", "2.0", 100)
        .with_commit(content(b"Rule.\n").with_template("python", &links("coding@2.0")))
        .with_release("python", "1.0", 100)
        .with_commit(content(b"Rule.\n").with_template("python", &links("coding")))
        .with_release("coding", "3.0", 200);

    let warned = warnings(&library);

    assert_eq!(warned, [python_unversioned(ChangeSinceLatest::NewerLinks)]);
}

// catches: a template whose every link without a version the release left without a version too
// reported as edited once a linked template is released, when its owner changed nothing.
#[test]
fn links_all_left_without_a_version_by_the_release_are_no_edit() {
    let linking_ghost = |library: MemoryStore| library.with_template("python", LINKS_GHOST);
    let library = MemoryLibrary::new(linking_ghost(content(b"Rule.\n")))
        .with_release("python", "1.0", 100)
        .with_commit(linking_ghost(content(b"Rule.\n")).with_template("ghost", LINKS_CODING))
        .with_release("ghost", "1.0", 200);

    let warned = warnings(&library);

    let expected = [
        unreleased("coding"),
        python_unversioned(ChangeSinceLatest::NewerLinks),
    ];
    assert_eq!(warned, expected);
}
