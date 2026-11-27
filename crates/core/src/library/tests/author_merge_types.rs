//! A merge type the target's format handler does not offer is refused when the template is
//! planned, as an apply would refuse it (TSK-101, ADR-011).

use super::author_support::{file, kept, link, request, written};
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{
    plan_new_template, plan_template_edit, AuthorError, AuthorRequest, AuthoredEntry, EntryProblem,
    FragmentSource, LibraryError, WrittenFragment,
};
use crate::merge_type::MergeType;

fn one_file(target: &str, merge_type: &str) -> AuthorRequest {
    request(
        "notes",
        vec![file(target, Some(merge_type), written("a", "a\n"))],
    )
}

fn refusal(entry: &str, target: &str, handler: &'static str, merge_type: MergeType) -> AuthorError {
    AuthorError::Library(LibraryError::InvalidEntry {
        template: "notes".to_string(),
        entry: entry.to_string(),
        problem: EntryProblem::UnsupportedMergeType {
            target: target.to_string(),
            handler,
            merge_type,
        },
    })
}

#[test]
fn append_on_a_markdown_target_is_refused_naming_entry_target_and_merge_type() {
    let error = plan_new_template(
        Library::of(&MemoryStore::default()),
        &one_file("CLAUDE.md", "append"),
    );

    let error = error.unwrap_err();
    assert_eq!(
        error,
        refusal("entry 1", "CLAUDE.md", "markdown", MergeType::Append)
    );
    let message = error.to_string();
    for named in ["entry 1", "`CLAUDE.md`", "`append`"] {
        assert!(message.contains(named), "{message}");
    }
}

#[test]
fn a_format_merge_type_on_another_format_is_refused() {
    let pairs = [
        (
            "Cargo.toml",
            "markdown-merge",
            "toml",
            MergeType::MarkdownMerge,
        ),
        (
            "notes.txt",
            "toml-override",
            "text",
            MergeType::TomlOverride,
        ),
        ("a.md", "prepend", "markdown", MergeType::Prepend),
    ];
    for (target, name, handler, merge_type) in pairs {
        let error = plan_new_template(
            Library::of(&MemoryStore::default()),
            &one_file(target, name),
        );
        assert_eq!(
            error.unwrap_err(),
            refusal("entry 1", target, handler, merge_type)
        );
    }
}

#[test]
fn supported_pairs_are_planned() {
    let pairs = [
        ("CLAUDE.md", "markdown-merge"),
        ("CLAUDE.md", "markdown-replace"),
        ("rustfmt.toml", "toml-merge"),
        ("notes.txt", "append-unique"),
        ("CLAUDE.md", "replace"),
        ("rustfmt.toml", "skip-if-exists"),
        ("logo.png", "replace"),
    ];
    for (target, merge_type) in pairs {
        let planned = plan_new_template(
            Library::of(&MemoryStore::default()),
            &one_file(target, merge_type),
        );
        assert!(planned.is_ok(), "{target} {merge_type}: {planned:?}");
    }
}

/// Binary content is whole-file, which offers only `replace` and `skip-if-exists`.
#[test]
fn append_of_binary_content_is_refused() {
    let binary = FragmentSource::Written(WrittenFragment {
        path: "logo".to_string(),
        bytes: vec![0xff, 0xfe, 0x00],
        executable: false,
    });
    let entries = vec![
        link("claude-base"),
        file("logo.bin", Some("append"), binary),
    ];

    let error = plan_new_template(
        Library::of(&MemoryStore::from_fixtures()),
        &request("notes", entries),
    );

    let expected = refusal("entry 2", "logo.bin", "whole-file", MergeType::Append);
    assert_eq!(error.unwrap_err(), expected);
}

/// A directory fragment's files land on their own targets, each with the entry's merge type.
#[test]
fn an_edit_is_refused_by_a_file_below_a_kept_folder() {
    let own = "[[entry]]\nfragment = \"notes/all\"\ntarget = \"docs\"\n";
    let store = MemoryStore::default()
        .with_template("notes", own)
        .with_directory("notes/all")
        .with_fragment_bytes("notes/all/a.txt", b"a\n")
        .with_fragment_bytes("notes/all/b.md", b"# B\n");
    let edit: Vec<AuthoredEntry> = vec![file("docs", Some("append"), kept("notes/all"))];

    let error = plan_template_edit(Library::of(&store), &request("notes", edit)).unwrap_err();

    assert_eq!(
        error,
        refusal("entry 1", "docs/b.md", "markdown", MergeType::Append)
    );
}
