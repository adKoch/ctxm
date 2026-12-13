//! The project's own layer flattened on top of a list of templates (TSK-158, REQ-009 §2.5).

use super::memory_store::MemoryStore;
use crate::draft::OwnFragment;
use crate::history::OwnFolder;
use crate::library::{
    flatten_list, flatten_with_own, EntryProblem, FlatEntry, Library, LibraryError, OwnLayer,
    ReadFrom, OWN_LAYER,
};
use crate::MergeType;

fn list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn writes_claude(fragment: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"CLAUDE.md\"\n")
}

/// `a` and `b` both write `CLAUDE.md`; `own` and `project` are templates named like an own mark.
fn library() -> MemoryStore {
    MemoryStore::default()
        .with_fragment("a.md")
        .with_fragment("b.md")
        .with_fragment("own.md")
        .with_fragment("project.md")
        .with_template("a", &writes_claude("a.md"))
        .with_template("b", &writes_claude("b.md"))
        .with_template("own", &writes_claude("own.md"))
        .with_template("project", &writes_claude("project.md"))
}

fn own(target: &str, merge_type: Option<MergeType>, render: bool) -> OwnFragment {
    OwnFragment {
        target: target.to_string(),
        merge_type,
        render,
        content: b"# Project\n".to_vec(),
    }
}

fn drafted(fragments: &[OwnFragment]) -> OwnLayer<'_> {
    OwnLayer {
        fragments,
        folder: OwnFolder::Draft,
    }
}

fn sources_for<'a>(entries: &'a [FlatEntry], target: &str) -> Vec<&'a str> {
    let for_target = entries.iter().filter(|entry| entry.target == target);
    for_target.map(|entry| entry.source.as_str()).collect()
}

#[test]
fn own_fragments_come_after_every_template_writing_the_same_target() {
    let fragments = [own("CLAUDE.md", None, false)];

    let whole = flatten_with_own(
        Library::of(&library()),
        &list(&["a", "b"]),
        drafted(&fragments),
    )
    .unwrap();

    assert_eq!(
        sources_for(&whole.entries, "CLAUDE.md"),
        ["a", "b", OWN_LAYER]
    );
}

#[test]
fn an_own_file_no_template_writes_is_an_entry_with_the_drafts_settings() {
    let rule = own(".claude/rules/project.md", Some(MergeType::Append), true);

    let whole = flatten_with_own(Library::of(&library()), &list(&["a"]), drafted(&[rule])).unwrap();

    let expected = FlatEntry {
        fragment: ".ctxm/draft/own/.claude/rules/project.md".to_string(),
        target: ".claude/rules/project.md".to_string(),
        merge_type: Some(MergeType::Append),
        render: true,
        target_format: crate::library::TemplateFormat::V1,
        source: OWN_LAYER.to_string(),
        read_from: ReadFrom::Now,
    };
    assert_eq!(whole.entries.last(), Some(&expected));
    assert_eq!(whole.entries.len(), 2);
}

/// catches: an error about an applied own part names the draft's folder, which no longer
/// exists once the draft is applied.
#[test]
fn an_own_entry_of_the_applied_layer_is_named_by_its_place_there() {
    let applied = OwnLayer {
        fragments: &[own("CLAUDE.md", None, true)],
        folder: OwnFolder::Applied,
    };

    let whole = flatten_with_own(Library::of(&library()), &list(&["a"]), applied).unwrap();

    let named = whole.entries.last().map(|entry| entry.fragment.as_str());
    assert_eq!(named, Some(".ctxm/own/CLAUDE.md"));
}

#[test]
fn own_entries_are_told_apart_from_templates_named_like_the_mark() {
    let fragments = [own("CLAUDE.md", None, false)];

    let whole = flatten_with_own(
        Library::of(&library()),
        &list(&["own", "project"]),
        drafted(&fragments),
    )
    .unwrap();

    let own_flags: Vec<_> = whole.entries.iter().map(FlatEntry::is_own).collect();
    assert_eq!(own_flags, [false, false, true]);
    assert_eq!(
        sources_for(&whole.entries, "CLAUDE.md"),
        ["own", "project", OWN_LAYER]
    );
}

#[test]
fn no_template_can_be_named_as_the_own_mark() {
    let refused = flatten_with_own(Library::of(&library()), &list(&[OWN_LAYER]), drafted(&[]));

    assert!(matches!(refused, Err(LibraryError::InvalidName { .. })));
}

#[test]
fn without_own_fragments_the_result_is_the_list_flattened_alone() {
    let names = list(&["a", "own", "b"]);

    let whole = flatten_with_own(Library::of(&library()), &names, drafted(&[])).unwrap();

    assert_eq!(
        whole,
        flatten_list(Library::of(&library()), &names).unwrap()
    );
}

#[test]
fn an_unsafe_or_repeated_own_target_is_refused() {
    let cases = [
        (vec![own("../outside.md", None, false)], "own fragment 1"),
        (
            vec![own("x.md", None, false), own("x.md", None, false)],
            "own fragment 2",
        ),
    ];
    for (fragments, label) in cases {
        let refused = flatten_with_own(Library::of(&library()), &list(&["a"]), drafted(&fragments))
            .unwrap_err();
        let LibraryError::InvalidEntry {
            template,
            entry,
            problem,
        } = refused
        else {
            panic!("{label}: {refused:?}");
        };
        assert_eq!((template.as_str(), entry.as_str()), (OWN_LAYER, label));
        let is_path_or_duplicate = matches!(
            problem,
            EntryProblem::UnsafePath { .. } | EntryProblem::Duplicate
        );
        assert!(is_path_or_duplicate, "{label}: {problem:?}");
    }
}
