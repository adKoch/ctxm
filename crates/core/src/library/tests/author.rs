//! Planning a template written from scratch (TSK-081, ADR-019 §1–2).

use std::collections::BTreeMap;

use super::author_support::{file, link, read_back, rendered, request, written, written_paths};
use super::memory_store::MemoryStore;
use crate::library::{
    flatten, plan_new_template, AuthorKind, AuthorRequest, FragmentItem, Item, Library, Manifest,
};

fn notes() -> AuthorRequest {
    let mut notes = request(
        "notes",
        vec![
            rendered(file(
                "CLAUDE.md",
                Some("markdown-merge"),
                written("CLAUDE.md", "# {{ team }}\n"),
            )),
            file("docs/a.txt", None, written("docs/a.txt", "a\n")),
        ],
    );
    notes.description = Some("Notes\n\nwith \"quotes\" and a\ttab".to_string());
    notes.variables = BTreeMap::from([("team".to_string(), "core".to_string())]);
    notes
}

fn fragment(path: &str, target: &str, merge_type: Option<&str>, render: bool) -> Item {
    Item::Fragment(FragmentItem {
        fragment: path.to_string(),
        target: target.to_string(),
        merge_type: merge_type.map(str::to_string),
        render,
    })
}

#[test]
fn a_new_template_reads_back_as_it_was_given() {
    let store = MemoryStore::from_fixtures();

    let plan = plan_new_template(Library::of(&store), &notes()).unwrap();

    let expected = Manifest {
        format: crate::library::TemplateFormat::V1,
        description: Some("Notes\n\nwith \"quotes\" and a\ttab".to_string()),
        forked_from: Vec::new(),
        variables: BTreeMap::from([("team".to_string(), "core".to_string())]),
        presets: BTreeMap::new(),
        items: vec![
            fragment("notes/CLAUDE.md", "CLAUDE.md", Some("markdown-merge"), true),
            fragment("notes/docs/a.txt", "docs/a.txt", None, false),
        ],
    };
    assert_eq!(read_back(&plan), expected);
}

#[test]
fn a_new_template_owns_its_fragments_under_its_folder() {
    let store = MemoryStore::from_fixtures();

    let plan = plan_new_template(Library::of(&store), &notes()).unwrap();

    assert_eq!(
        written_paths(&plan),
        ["notes/CLAUDE.md", "notes/docs/a.txt"]
    );
    assert_eq!(plan.writes[0].bytes, b"# {{ team }}\n");
    assert!(plan.removals.is_empty());
    assert_eq!(plan.kind, AuthorKind::New);
    assert!(plan.manifest_changed);
    assert_eq!(plan.message, "Create template notes");
}

/// Its `template.toml` is `""`, the same text a missing one reads as, yet it must be stored (TSK-091).
#[test]
fn an_empty_new_template_still_changes_the_library() {
    let plan = plan_new_template(
        Library::of(&MemoryStore::from_fixtures()),
        &request("empty", vec![]),
    )
    .unwrap();

    assert_eq!(plan.manifest, "");
    assert!(plan.manifest_changed);
    assert!(!plan.changes_nothing());
    assert!(plan.writes.is_empty() && plan.entries.is_empty());
}

#[test]
fn a_planned_template_flattens_once_stored() {
    let plan = plan_new_template(Library::of(&MemoryStore::from_fixtures()), &notes()).unwrap();
    let mut stored = MemoryStore::from_fixtures().with_template("notes", &plan.manifest);
    for write in &plan.writes {
        stored = stored.with_fragment_bytes(&write.path, &write.bytes);
    }

    let flattened = flatten(Library::of(&stored), "notes").unwrap();

    assert_eq!(flattened.entries.len(), 2);
    assert_eq!(flattened.variables["team"], "core");
}

#[test]
fn two_entries_may_share_one_written_fragment() {
    let shared = request(
        "notes",
        vec![
            file("a.md", None, written("x.md", "x")),
            file("b.md", None, written("x.md", "x")),
        ],
    );

    let plan = plan_new_template(Library::of(&MemoryStore::default()), &shared).unwrap();

    assert_eq!(written_paths(&plan), ["notes/x.md"]);
    assert_eq!(plan.entries.len(), 2);
}

#[test]
fn a_new_template_may_link_an_existing_one() {
    let linking = request(
        "notes",
        vec![
            link("claude-base"),
            file("a.md", None, written("a.md", "a")),
        ],
    );

    let plan = plan_new_template(Library::of(&MemoryStore::from_fixtures()), &linking).unwrap();

    assert_eq!(
        read_back(&plan).items[0],
        Item::Link("claude-base".to_string())
    );
}

#[test]
fn a_template_with_no_entries_is_a_valid_empty_template() {
    let empty = request("notes", Vec::new());

    let plan = plan_new_template(Library::of(&MemoryStore::default()), &empty).unwrap();

    assert!(read_back(&plan).items.is_empty());
    assert!(plan.writes.is_empty());
}

#[test]
fn quotes_and_brackets_in_a_target_stay_one_string() {
    let target = "a\"] [x] = \"y.md";
    let quoted = request("notes", vec![file(target, None, written("a.md", "a"))]);

    let plan = plan_new_template(Library::of(&MemoryStore::default()), &quoted).unwrap();

    assert_eq!(
        read_back(&plan).items,
        [fragment("notes/a.md", target, None, false)]
    );
}
