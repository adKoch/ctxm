//! Join by link (TSK-046): the new template links its sources in order, flattens like them
//! joined, and is refused as a copy is, before anything is stored. Composing with a choice per
//! source (TSK-069) gives the same plans and the same flattened result.

use super::copy_modes::mixed;
use super::copying::request as copy_request;
use super::memory_store::MemoryStore;
use crate::library::{
    compose, compose_copy, compose_link, flatten, CopyError, EntryProblem, Item, Library,
    LibraryError, LinkRequest, Manifest, PathProblem,
};

fn request(name: &str, sources: &[&str]) -> LinkRequest {
    LinkRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
    }
}

fn refusal(store: &MemoryStore, name: &str, sources: &[&str]) -> CopyError {
    compose_link(Library::of(store), &request(name, sources)).unwrap_err()
}

#[test]
fn the_template_links_every_source_in_the_given_order_and_owns_nothing() {
    let store = MemoryStore::from_fixtures();

    let plan = compose_link(Library::of(&store), &request("my-game", &["game", "rust"])).unwrap();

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
    let plan = compose_link(Library::of(&store), &request("my-game", &["rust", "game"])).unwrap();

    let stored = store.with_template(&plan.template, &plan.manifest);

    let linked = flatten(Library::of(&stored), "my-game").unwrap();
    let expected = flatten(Library::of(&reference), "joined").unwrap();
    assert_eq!(linked.entries, expected.entries);
    assert_eq!(linked.variables, expected.variables);
}

#[test]
fn composing_every_source_followed_or_every_source_copied_gives_the_earlier_plans() {
    let store = MemoryStore::from_fixtures();
    let names = ["rust", "game"];
    let all = |follow: bool| mixed("my-game", &names.map(|name| (name, follow)));

    let followed = compose(Library::of(&store), &all(true)).unwrap();
    let copied = compose(Library::of(&store), &all(false)).unwrap();

    let linked = compose_link(Library::of(&store), &request("my-game", &names)).unwrap();
    let parsed = |manifest: &str| Manifest::parse("my-game", manifest).unwrap();
    assert_eq!(parsed(&followed.manifest), parsed(&linked.manifest));
    assert_eq!(
        (&followed.message, &followed.fragments),
        (&linked.message, &linked.fragments)
    );
    assert_eq!(
        copied,
        compose_copy(Library::of(&store), &copy_request("my-game", &names)).unwrap()
    );
}

#[test]
fn copied_sources_override_each_other_across_a_followed_one_as_linking_them_does() {
    let entry = |merge: &str| {
        format!("[[entry]]\nfragment = \"x.md\"\ntarget = \"X.md\"\nmerge-type = \"{merge}\"\n")
    };
    let store = MemoryStore::from_fixtures()
        .with_fragment("x.md")
        .with_template("first", &entry("append-unique"))
        .with_template("last", &entry("replace"))
        .with_template("linker", "[[entry]]\nlink = \"first\"\n[[entry]]\nlink = \"claude-base\"\n[[entry]]\nlink = \"last\"\n");
    let sources = [("first", false), ("claude-base", true), ("last", false)];
    let plan = compose(Library::of(&store), &mixed("t", &sources)).unwrap();

    let stored = store
        .with_template("t", &plan.manifest)
        .with_fragment("t/x.md");

    let effects = |name: &str| {
        let entries = flatten(Library::of(&stored), name).unwrap().entries;
        entries
            .into_iter()
            .map(|e| (e.target, e.merge_type))
            .collect::<Vec<_>>()
    };
    assert_eq!(effects("t"), effects("linker"));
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
            version: None,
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
