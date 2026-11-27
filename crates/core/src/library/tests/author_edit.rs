//! Planning an edit of a local template (TSK-081, ADR-019 §3): only what changed is written, and
//! only own fragments no one uses any more are removed.

use super::author_support::{
    file, fragment, kept, link, read_back, request, target, written, written_paths,
};
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{plan_template_edit, AuthorKind, AuthorRequest, Item};

/// A template made by this planner: own fragments under `notes/`.
const NOTES: &str = "\
[template]
description = \"Notes\"

# the main file
[[entry]]
fragment = \"notes/CLAUDE.md\"
target = \"CLAUDE.md\"

[[entry]]
fragment = \"notes/a.md\"
target = \"a.md\"

[[entry]]
fragment = \"notes/b.md\"
target = \"b.md\"
";

fn library() -> MemoryStore {
    MemoryStore::from_fixtures()
        .with_template("notes", NOTES)
        .with_fragment_bytes("notes/CLAUDE.md", b"main")
        .with_fragment_bytes("notes/a.md", b"a")
        .with_fragment_bytes("notes/b.md", b"b")
}

/// Changes `a.md`, keeps `CLAUDE.md`, drops `b.md`, adds `c.md`.
fn edit_of_notes() -> AuthorRequest {
    let mut edit = request(
        "notes",
        vec![
            file("CLAUDE.md", None, written("CLAUDE.md", "main")),
            file("a.md", None, written("a.md", "a, changed")),
            file("c.md", None, written("c.md", "c")),
        ],
    );
    edit.description = Some("Notes".to_string());
    edit
}

#[test]
fn an_edit_writes_only_the_changed_and_new_fragments() {
    let plan = plan_template_edit(Library::of(&library()), &edit_of_notes()).unwrap();

    assert_eq!(written_paths(&plan), ["notes/a.md", "notes/c.md"]);
    assert_eq!(plan.removals, ["notes/b.md"]);
    assert_eq!(plan.kind, AuthorKind::Edit);
    assert_eq!(plan.message, "Change template notes");
}

#[test]
fn an_edit_keeps_the_layout_and_comments_of_entries_that_stay() {
    let plan = plan_template_edit(Library::of(&library()), &edit_of_notes()).unwrap();

    assert!(plan
        .manifest
        .starts_with("[template]\ndescription = \"Notes\"\n\n# the main file\n[[entry]]"));
    let targets: Vec<_> = read_back(&plan).items.iter().map(target).collect();
    assert_eq!(targets, ["CLAUDE.md", "a.md", "c.md"]);
}

#[test]
fn an_edit_that_gives_back_the_template_changes_nothing() {
    let same = request(
        "notes",
        vec![
            file("CLAUDE.md", None, kept("notes/CLAUDE.md")),
            file("a.md", None, written("a.md", "a")),
            file("b.md", None, written("b.md", "b")),
        ],
    );
    let same = AuthorRequest {
        description: Some("Notes".to_string()),
        ..same
    };

    let plan = plan_template_edit(Library::of(&library()), &same).unwrap();

    assert!(plan.changes_nothing());
    assert_eq!(plan.manifest, NOTES);
}

#[test]
fn a_dropped_own_fragment_another_template_uses_is_kept() {
    let other = "[[entry]]\nfragment = \"notes/b.md\"\ntarget = \"b.md\"\n";
    let store = library().with_template("other", other);

    let plan = plan_template_edit(Library::of(&store), &edit_of_notes()).unwrap();

    assert!(plan.removals.is_empty());
}

#[test]
fn an_unreadable_template_naming_a_dropped_fragment_keeps_it() {
    let store = library().with_template("broken", "not toml ] notes/b.md");

    let plan = plan_template_edit(Library::of(&store), &edit_of_notes()).unwrap();

    assert!(plan.removals.is_empty());
}

#[test]
fn a_hand_made_template_keeps_its_files_where_they_are() {
    let edit = request(
        "claude-base",
        vec![
            file(
                "CLAUDE.md",
                Some("markdown-replace"),
                kept("claude/CLAUDE.md"),
            ),
            file("notes.md", None, written("notes.md", "n")),
        ],
    );

    let plan = plan_template_edit(Library::of(&MemoryStore::from_fixtures()), &edit).unwrap();

    assert_eq!(written_paths(&plan), ["claude-base/notes.md"]);
    assert!(plan.removals.is_empty(), "claude/ is not its own folder");
    let fragments: Vec<_> = read_back(&plan).items.iter().map(fragment).collect();
    assert_eq!(fragments, ["claude/CLAUDE.md", "claude-base/notes.md"]);
}

#[test]
fn a_composed_template_keeps_its_links_and_forked_from() {
    let composed =
        "[template]\nforked-from = [\"rust@abc\"]\n\n[[entry]]\nlink = \"claude-base\"\n";
    let store = MemoryStore::from_fixtures().with_template("mixed", composed);
    let edit = request(
        "mixed",
        vec![
            link("claude-base"),
            file("x.md", None, written("x.md", "x")),
        ],
    );

    let plan = plan_template_edit(Library::of(&store), &edit).unwrap();

    let read = read_back(&plan);
    assert_eq!(read.forked_from, ["rust@abc"]);
    assert_eq!(read.items[0], Item::Link("claude-base".to_string()));
}

#[test]
fn a_dropped_directory_fragment_is_removed_file_by_file() {
    let skill = "[[entry]]\nfragment = \"notes/skill\"\ntarget = \".claude/skills/s\"\n";
    let store = MemoryStore::default()
        .with_template("notes", skill)
        .with_directory("notes/skill")
        .with_fragment_bytes("notes/skill/SKILL.md", b"s")
        .with_fragment_bytes("notes/skill/run.sh", b"r");

    let plan = plan_template_edit(Library::of(&store), &request("notes", Vec::new())).unwrap();

    assert_eq!(
        plan.removals,
        ["notes/skill/SKILL.md", "notes/skill/run.sh"]
    );
}

#[test]
fn reordered_entries_and_new_variables_read_back_in_the_new_order() {
    let mut reordered = request(
        "notes",
        vec![
            file("b.md", None, kept("notes/b.md")),
            file("CLAUDE.md", None, kept("notes/CLAUDE.md")),
        ],
    );
    reordered.variables = [("team".to_string(), "core".to_string())].into();

    let plan = plan_template_edit(Library::of(&library()), &reordered).unwrap();

    let read = read_back(&plan);
    let targets: Vec<_> = read.items.iter().map(target).collect();
    assert_eq!(targets, ["b.md", "CLAUDE.md"]);
    assert_eq!(read.variables["team"], "core");
    assert_eq!(read.description, None);
}
