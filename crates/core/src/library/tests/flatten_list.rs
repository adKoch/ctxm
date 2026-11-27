//! Flattening an ordered list of templates as one whole (TSK-151, ADR-022 §1): the list behaves
//! like a links-only template linking them in order, and has no name of its own.

use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{flatten, flatten_list, Flattened, LibraryError};

fn list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn links(names: &[&str]) -> String {
    let link = |name: &&str| format!("[[entry]]\nlink = \"{name}\"\n");
    names.iter().map(link).collect()
}

fn own(fragment: &str, merge_type: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"{fragment}\"\nmerge-type = \"{merge_type}\"\n")
}

/// `coding` is a base both `a` and `b` link; `a` and `b` each own `shared.md` with their own
/// merge type, and an entry of their own.
fn shared_base() -> MemoryStore {
    let a = format!(
        "{}{}{}",
        links(&["coding"]),
        own("a.md", "replace"),
        own("shared.md", "replace")
    );
    let b = format!(
        "{}{}{}",
        links(&["coding"]),
        own("b.md", "replace"),
        own("shared.md", "append-unique")
    );
    MemoryStore::default()
        .with_fragment("coding.md")
        .with_fragment("a.md")
        .with_fragment("b.md")
        .with_fragment("shared.md")
        .with_template("coding", &own("coding.md", "replace"))
        .with_template("a", &a)
        .with_template("b", &b)
        .with_template("a-then-b", &links(&["a", "b"]))
        .with_template("b-then-a", &links(&["b", "a"]))
}

fn sources(flattened: &Flattened) -> Vec<(&str, &str)> {
    let entries = flattened.entries.iter();
    entries
        .map(|entry| (entry.fragment.as_str(), entry.source.as_str()))
        .collect()
}

#[test]
fn two_templates_sharing_a_base_flatten_as_one_whole() {
    let store = shared_base();

    let whole = flatten_list(Library::of(&store), &list(&["a", "b"])).unwrap();

    assert_eq!(
        sources(&whole),
        [
            ("coding.md", "coding"),
            ("a.md", "a"),
            ("shared.md", "b"),
            ("b.md", "b")
        ]
    );
}

#[test]
fn the_list_order_decides_as_the_order_of_links_does() {
    let store = shared_base();

    for (names, linker) in [(["a", "b"], "a-then-b"), (["b", "a"], "b-then-a")] {
        let whole = flatten_list(Library::of(&store), &list(&names)).unwrap();
        let linked = flatten(Library::of(&store), linker).unwrap();
        assert_eq!(whole.entries, linked.entries, "{names:?}");
        assert_eq!(whole.variables, linked.variables, "{names:?}");
    }
}

#[test]
fn a_list_of_one_equals_the_template_alone() {
    let store = MemoryStore::from_fixtures();

    for name in ["claude-base", "rust", "game"] {
        assert_eq!(
            flatten_list(Library::of(&store), &list(&[name])).unwrap(),
            flatten(Library::of(&store), name).unwrap()
        );
    }
}

#[test]
fn the_variables_of_later_templates_win() {
    let store = MemoryStore::default()
        .with_template("x", "[variables]\nshared = \"x\"\nonly_x = \"x\"\n")
        .with_template("y", "[variables]\nshared = \"y\"\n");

    let whole = flatten_list(Library::of(&store), &list(&["x", "y"])).unwrap();

    assert_eq!(whole.variables["shared"], "y");
    assert_eq!(whole.variables["only_x"], "x");
}

#[test]
fn a_template_missing_from_the_library_is_refused_by_its_name() {
    let store = MemoryStore::from_fixtures();

    let error = flatten_list(Library::of(&store), &list(&["rust", "missing"])).unwrap_err();

    assert_eq!(error, flatten(Library::of(&store), "missing").unwrap_err());
    assert!(
        matches!(&error, LibraryError::UnknownTemplate { template, .. } if template == "missing"),
        "{error}"
    );
}

#[test]
fn a_template_whose_links_loop_is_refused_as_when_linked() {
    let store = MemoryStore::from_fixtures()
        .with_template("loop", &links(&["back"]))
        .with_template("back", &links(&["loop"]))
        .with_template("linker", &links(&["rust", "loop"]));

    let error = flatten_list(Library::of(&store), &list(&["rust", "loop"])).unwrap_err();

    assert_eq!(error, flatten(Library::of(&store), "linker").unwrap_err());
    assert!(
        error.to_string().contains("loop -> back -> loop"),
        "{error}"
    );
}

#[test]
fn a_name_that_is_not_canonical_is_refused_as_flatten_refuses_it() {
    let store = MemoryStore::from_fixtures();

    let error = flatten_list(Library::of(&store), &list(&["rust", "../x"])).unwrap_err();

    assert_eq!(error, flatten(Library::of(&store), "../x").unwrap_err());
}
