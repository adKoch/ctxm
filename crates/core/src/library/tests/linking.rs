//! Join by link (TSK-046): the new template links its sources in order, flattens like them
//! joined, and is refused as a copy is, before anything is stored.

use super::memory_store::MemoryStore;
use crate::library::{
    compose_link, flatten, CopyError, EntryProblem, Item, LibraryError, LinkRequest, Manifest,
    PathProblem,
};

fn request(name: &str, sources: &[&str]) -> LinkRequest {
    LinkRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
    }
}

fn refusal(store: &MemoryStore, name: &str, sources: &[&str]) -> CopyError {
    compose_link(store, &request(name, sources)).unwrap_err()
}

#[test]
fn the_template_links_every_source_in_the_given_order_and_owns_nothing() {
    let store = MemoryStore::from_fixtures();

    let plan = compose_link(&store, &request("my-game", &["game", "rust"])).unwrap();

    assert_eq!(plan.template, "my-game");
    assert!(plan.fragments.is_empty());
    assert_eq!(plan.message, "Link game, rust into template my-game");
    let manifest = Manifest::parse("my-game", &plan.manifest).unwrap();
    let links: Vec<&str> = manifest
        .items
        .iter()
        .map(|item| match item {
            Item::Link(name) => name.as_str(),
            Item::Fragment(_) => panic!("a linked template owns no fragment"),
        })
        .collect();
    assert_eq!(links, ["game", "rust"]);
    assert!(manifest.forked_from.is_empty());
}

#[test]
fn the_stored_template_flattens_like_its_sources_joined() {
    let store = MemoryStore::from_fixtures();
    let joined = "[[entry]]\nlink = \"rust\"\n\n[[entry]]\nlink = \"game\"\n";
    let reference = MemoryStore::from_fixtures().with_template("joined", joined);
    let plan = compose_link(&store, &request("my-game", &["rust", "game"])).unwrap();

    let stored = store.with_template(&plan.template, &plan.manifest);

    let linked = flatten(&stored, "my-game").unwrap();
    let expected = flatten(&reference, "joined").unwrap();
    assert_eq!(linked.entries, expected.entries);
    assert_eq!(linked.variables, expected.variables);
}

#[test]
fn a_name_that_is_taken_or_not_canonical_is_refused() {
    let store = MemoryStore::from_fixtures();

    assert_eq!(
        refusal(&store, "rust", &["game"]),
        CopyError::TemplateExists("rust".to_string())
    );
    for name in ["../x", "x/", "a//b", "", "/abs", "a\\b"] {
        let error = refusal(&store, name, &["game"]);
        assert!(
            matches!(error, CopyError::Library(LibraryError::InvalidName { .. })),
            "{name:?}: {error}"
        );
    }
}

#[test]
fn a_name_with_a_git_segment_is_an_invalid_name() {
    let store = MemoryStore::from_fixtures();

    for name in [".git", "a/.git/b"] {
        let expected = LibraryError::InvalidName {
            name: name.to_string(),
            problem: PathProblem::GitFolder,
        };
        let error = refusal(&store, name, &["rust"]);
        assert_eq!(error, CopyError::Library(expected), "{name:?}");
    }
}

#[test]
fn no_source_or_a_source_twice_is_refused() {
    let store = MemoryStore::from_fixtures();

    assert_eq!(refusal(&store, "new", &[]), CopyError::NoSources);
    assert_eq!(
        refusal(&store, "new", &["rust", "game", "rust"]),
        CopyError::DuplicateSource("rust".to_string())
    );
}

#[test]
fn a_missing_or_broken_source_is_refused() {
    let store = MemoryStore::from_fixtures()
        .with_template("broken", "[[entry]]\nlink = \"nope\"")
        .with_template(
            "no-fragment",
            "[[entry]]\nfragment = \"gone\"\ntarget = \"a\"\n",
        );

    let missing = refusal(&store, "new", &["rust", "missing"]);
    let broken = refusal(&store, "new", &["broken"]);
    let no_fragment = refusal(&store, "new", &["no-fragment"]);

    for error in [missing, broken] {
        assert!(
            matches!(
                error,
                CopyError::Library(LibraryError::UnknownTemplate { .. })
            ),
            "{error}"
        );
    }
    assert!(
        matches!(
            no_fragment,
            CopyError::Library(LibraryError::InvalidEntry {
                problem: EntryProblem::MissingFragment(_),
                ..
            })
        ),
        "{no_fragment}"
    );
}

#[test]
fn a_source_linking_back_to_the_new_name_is_a_cycle() {
    let store = MemoryStore::from_fixtures().with_template("loop", "[[entry]]\nlink = \"new\"\n");

    let error = refusal(&store, "new", &["rust", "loop"]);

    assert!(
        matches!(error, CopyError::Library(LibraryError::Cycle { .. })),
        "{error}"
    );
    assert!(error.to_string().contains("new -> loop -> new"), "{error}");
}
