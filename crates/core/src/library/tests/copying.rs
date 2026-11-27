//! Join by copy (TSK-022): composing a plan from the fixture library; the git side has its own tests.

use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{
    compose_copy, flatten, CopyPlan, CopyRequest, FlatEntry, Item, LibraryStore, Manifest,
};
use crate::MergeType;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

pub fn request(name: &str, sources: &[&str]) -> CopyRequest {
    CopyRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
        commit: COMMIT.to_string(),
    }
}

/// The library after the plan was stored.
fn with_plan(store: MemoryStore, plan: &CopyPlan) -> MemoryStore {
    let mut store = store.with_template(&plan.template, &plan.manifest);
    for fragment in &plan.fragments {
        store = store.with_fragment_bytes(&fragment.path, &fragment.bytes);
    }
    store
}

/// What an entry does to a project, without where its fragment lives or who owns it.
fn effect(entry: &FlatEntry) -> (String, Option<MergeType>, bool) {
    (entry.target.clone(), entry.merge_type, entry.render)
}

fn linking_template(first: &str, second: &str) -> MemoryStore {
    let text = format!("[[entry]]\nlink = \"{first}\"\n\n[[entry]]\nlink = \"{second}\"\n");
    MemoryStore::from_fixtures().with_template("linker", &text)
}

#[test]
fn a_copy_flattens_like_a_template_linking_the_sources() {
    let store = linking_template("rust", "game");
    let plan = compose_copy(Library::of(&store), &request("my-game", &["rust", "game"])).unwrap();
    let copied = with_plan(MemoryStore::from_fixtures(), &plan);

    let flattened = flatten(Library::of(&copied), "my-game").unwrap();

    let linked = flatten(Library::of(&store), "linker").unwrap();
    let effects = |entries: &[FlatEntry]| entries.iter().map(effect).collect::<Vec<_>>();
    assert_eq!(effects(&flattened.entries), effects(&linked.entries));
    assert_eq!(flattened.variables, linked.variables);
}

#[test]
fn the_copy_has_no_links_and_records_every_source_at_the_commit() {
    let store = MemoryStore::from_fixtures();

    let plan = compose_copy(Library::of(&store), &request("my-game", &["rust", "game"])).unwrap();

    let manifest = Manifest::parse("my-game", &plan.manifest).unwrap();
    assert!(manifest
        .items
        .iter()
        .all(|item| matches!(item, Item::Fragment(_))));
    let expected = [format!("rust@{COMMIT}"), format!("game@{COMMIT}")];
    assert_eq!(manifest.forked_from, expected);
}

#[test]
fn the_copy_keeps_the_original_bytes_when_a_source_fragment_changes() {
    let store = MemoryStore::from_fixtures();
    let original = store.read_fragment("rust/rustfmt.toml").unwrap();
    let plan = compose_copy(Library::of(&store), &request("my-game", &["rust"])).unwrap();
    let later = MemoryStore::from_fixtures().with_fragment_bytes("rust/rustfmt.toml", b"new");

    let copied = with_plan(later, &plan);

    let entries = flatten(Library::of(&copied), "my-game").unwrap().entries;
    let owned = entries.iter().find(|e| e.target == "rustfmt.toml").unwrap();
    assert_eq!(owned.fragment, "my-game/rust/rustfmt.toml");
    assert_eq!(copied.read_fragment(&owned.fragment).unwrap(), original);
}

#[test]
fn variables_come_along_with_the_later_source_overriding() {
    let store = MemoryStore::from_fixtures();

    let plan = compose_copy(
        Library::of(&store),
        &request("my-game", &["claude-base", "game"]),
    )
    .unwrap();

    let manifest = Manifest::parse("my-game", &plan.manifest).unwrap();
    assert_eq!(manifest.variables["test_command"], "cargo test");
    assert_eq!(manifest.variables["engine"], "bevy");
}

#[test]
fn a_directory_fragment_is_copied_file_by_file() {
    let entry = "[[entry]]\nfragment = \"skill\"\ntarget = \".claude/skill\"\n";
    let store = MemoryStore::default()
        .with_template("skills", entry)
        .with_directory("skill")
        .with_directory("skill/deep")
        .with_fragment_bytes("skill/SKILL.md", b"one")
        .with_fragment_bytes("skill/deep/more.md", b"two");

    let plan = compose_copy(Library::of(&store), &request("mine", &["skills"])).unwrap();

    let paths: Vec<_> = plan.fragments.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["mine/skill/SKILL.md", "mine/skill/deep/more.md"]);
    let copied = with_plan(MemoryStore::default(), &plan);
    assert_eq!(
        copied.read_fragment("mine/skill/deep/more.md").unwrap(),
        Some(b"two".to_vec())
    );
}

#[test]
fn a_directory_fragment_and_a_file_inside_it_are_copied_once() {
    let uses = |fragment: &str| {
        format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"t/{fragment}\"\n")
    };
    let store = MemoryStore::default()
        .with_template("a", &uses("skills/s"))
        .with_template("b", &uses("skills/s/SKILL.md"))
        .with_directory("skills")
        .with_directory("skills/s")
        .with_fragment_bytes("skills/s/SKILL.md", b"one");

    let plan = compose_copy(Library::of(&store), &request("new", &["a", "b"])).unwrap();

    let paths: Vec<_> = plan.fragments.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["new/skills/s/SKILL.md"]);
    assert!(flatten(
        Library::of(&with_plan(store.with_directory("new/skills/s"), &plan)),
        "new"
    )
    .is_ok());
}

#[test]
fn the_commit_message_names_the_sources() {
    let store = MemoryStore::from_fixtures();

    let plan = compose_copy(Library::of(&store), &request("my-game", &["rust", "game"])).unwrap();

    assert_eq!(plan.message, "Copy rust, game into template my-game");
}
