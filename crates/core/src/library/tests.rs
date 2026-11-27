//! Flattening scenarios of TSK-010; refusals and the file format have their own modules.

mod author;
mod author_edit;
mod author_edit_refusals;
mod author_marks;
mod author_merge_types;
mod author_refusals;
mod author_support;
pub(crate) mod changed_since_release;
mod copy_modes;
mod copy_refusals;
mod copying;
mod flatten_list;
mod format;
mod library_status;
mod lineage;
mod lineage_problems;
mod linking;
pub(crate) mod memory_library;
pub(crate) mod memory_store;
mod own_layer;
mod paths;
mod refusals;
mod release_listing;
mod release_plan_link_refusals;
mod release_plan_marks;
mod release_plan_refusals;
mod release_plan_writes;
mod release_planning;
pub(crate) mod release_support;
mod release_writing;
mod releases_reach_readers;
mod version_grammar;
mod version_order;
mod version_reference;
pub(crate) mod version_support;
mod versioned_link_problems;
mod versioned_links;
mod versioned_reads;

use memory_store::MemoryStore;

use crate::library::{flatten, FlatEntry, Library, ReadFrom};
use crate::MergeType;

fn entry(source: &str, fragment: &str, target: &str, merge_type: Option<MergeType>) -> FlatEntry {
    FlatEntry {
        fragment: fragment.to_string(),
        target: target.to_string(),
        merge_type,
        render: false,
        source: source.to_string(),
        read_from: ReadFrom::Now,
    }
}

#[test]
fn a_template_flattens_to_its_fragments_in_order() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "claude-base").unwrap();

    let mut base = entry(
        "claude-base",
        "claude/CLAUDE.md",
        "CLAUDE.md",
        Some(MergeType::MarkdownMerge),
    );
    base.render = true;
    assert_eq!(
        flattened.entries,
        vec![
            base,
            entry(
                "claude-base",
                "claude/workflow.md",
                "docs/workflow.md",
                Some(MergeType::Replace)
            ),
            entry(
                "claude-base",
                "claude/gitignore",
                ".gitignore",
                Some(MergeType::AppendUnique)
            ),
        ]
    );
}

#[test]
fn a_linked_template_is_included_in_place_and_own_entries_override_it() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "rust").unwrap();

    let fragments: Vec<_> = flattened
        .entries
        .iter()
        .map(|e| e.fragment.as_str())
        .collect();
    assert_eq!(
        fragments,
        [
            "claude/CLAUDE.md",
            "claude/workflow.md",
            "claude/gitignore",
            "rust/CLAUDE.md",
            "rust/rustfmt.toml"
        ]
    );
    let shared = &flattened.entries[1];
    assert_eq!(shared.source, "rust");
    assert_eq!(shared.merge_type, Some(MergeType::MarkdownReplace));
}

#[test]
fn a_template_reached_twice_is_included_once_at_the_first_place() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "game").unwrap();

    let fragments: Vec<_> = flattened
        .entries
        .iter()
        .map(|e| e.fragment.as_str())
        .collect();
    assert_eq!(
        fragments,
        [
            "claude/CLAUDE.md",
            "claude/workflow.md",
            "claude/gitignore",
            "rust/CLAUDE.md",
            "rust/rustfmt.toml",
            "game/design.md"
        ]
    );
}

#[test]
fn variables_come_from_the_outer_template_last() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "game").unwrap();

    assert_eq!(flattened.variables["test_command"], "cargo test");
    assert_eq!(flattened.variables["engine"], "bevy");
}

#[test]
fn the_preview_lists_every_entry_with_its_source() {
    let store = MemoryStore::from_fixtures();

    let preview = flatten(Library::of(&store), "rust").unwrap().preview();

    assert!(preview.contains("claude/workflow.md -> docs/workflow.md (markdown-replace) from rust"));
    assert!(preview
        .contains("claude/CLAUDE.md -> CLAUDE.md (markdown-merge, rendered) from claude-base"));
    assert!(preview.contains("variable test_command = \"cargo test\""));
}

fn linking(names: &[&str]) -> String {
    let link = |name: &&str| format!("[[entry]]\nlink = \"{name}\"\n");
    names.iter().map(link).collect()
}

#[test]
fn a_template_reached_through_two_linked_templates_is_included_once() {
    let own = "[[entry]]\nfragment = \"a.md\"\ntarget = \"a.md\"\n";
    let store = MemoryStore::default()
        .with_fragment("a.md")
        .with_template("a", own)
        .with_template("b", &linking(&["a"]))
        .with_template("c", &linking(&["a"]))
        .with_template("d", &linking(&["b", "c"]));

    let flattened = flatten(Library::of(&store), "d").unwrap();

    assert_eq!(flattened.entries, vec![entry("a", "a.md", "a.md", None)]);
}

#[test]
fn the_override_of_a_linked_entry_survives_a_diamond() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "game").unwrap();

    let workflow = &flattened.entries[1];
    assert_eq!(workflow.source, "rust");
    assert_eq!(workflow.merge_type, Some(MergeType::MarkdownReplace));
}

#[test]
fn an_error_cannot_be_forged_through_a_variable_name() {
    let text = "[variables]\n\"x\\ny = z\" = \"v\"\n";
    let store = MemoryStore::default().with_template("t", text);

    let message = flatten(Library::of(&store), "t").unwrap_err().to_string();

    assert_eq!(message.lines().count(), 1);
    assert!(message.contains("x\\ny = z"));
}

#[test]
fn an_entry_without_a_merge_type_keeps_none_for_the_handler_default() {
    let store = MemoryStore::from_fixtures();

    let flattened = flatten(Library::of(&store), "game").unwrap();

    let design = flattened.entries.last().unwrap();
    assert_eq!(design.merge_type, None);
}
