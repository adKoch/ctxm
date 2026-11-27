//! Flattening a real Claude-workflow library read through the git adapter (TSK-010, TSK-012, TSK-023).

use ctxm_core::library::Library;
use ctxm_core::library::{flatten, LibraryError};
use ctxm_core::MergeType;
use ctxm_e2e::claude_library::{claude_workflow_library, flatten_ok, CLAUDE_FRAGMENT};
use ctxm_e2e::library_repo::LibraryRepo;

fn targets(entries: &[ctxm_core::library::FlatEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.target.as_str()).collect()
}

#[test]
fn a_template_flattens_to_its_entries_in_order_with_their_settings() {
    let (library, _) = claude_workflow_library();
    let flattened = flatten_ok(&library.open(), "claude-base");
    assert_eq!(
        targets(&flattened.entries),
        [
            "CLAUDE.md",
            ".claude/settings.toml",
            ".claude/skills/review"
        ]
    );
    let first = &flattened.entries[0];
    assert_eq!(first.merge_type, Some(MergeType::MarkdownMerge));
    assert!(first.render && first.source == "claude-base" && first.fragment == "claude/CLAUDE.md");
    assert!(!flattened.entries[1].render);
}

#[test]
fn a_linked_template_lands_in_place_and_an_own_entry_overrides_it_once() {
    let (library, _) = claude_workflow_library();
    let flattened = flatten_ok(&library.open(), "game");
    let rustfmt: Vec<_> = flattened
        .entries
        .iter()
        .filter(|e| e.fragment == "rust/rustfmt.toml")
        .collect();
    assert_eq!(rustfmt.len(), 1, "shared entry appears once");
    assert_eq!(rustfmt[0].merge_type, Some(MergeType::TomlOverride));
    assert_eq!(rustfmt[0].source, "game");
    assert_eq!(
        flattened.entries[0].target, "CLAUDE.md",
        "linked entries come first, where the link is"
    );
}

#[test]
fn a_template_reached_twice_is_included_once_at_the_first_place() {
    let (library, _) = claude_workflow_library();
    let flattened = flatten_ok(&library.open(), "game");
    let base = flattened
        .entries
        .iter()
        .filter(|e| e.source == "claude-base")
        .count();
    assert_eq!(base, 3);
    let claude_md = flattened
        .entries
        .iter()
        .filter(|e| e.fragment == "claude/CLAUDE.md")
        .count();
    assert_eq!(claude_md, 1);
    assert_eq!(flattened.entries[0].fragment, "claude/CLAUDE.md");
}

#[test]
fn variables_of_the_outer_template_win() {
    let (library, _) = claude_workflow_library();
    let flattened = flatten_ok(&library.open(), "game");
    assert_eq!(flattened.variables["lang"], "gdscript");
    assert_eq!(flattened.variables["test_command"], "cargo test");
}

#[test]
fn the_preview_lists_every_entry_and_variable_without_forgeable_lines() {
    let (library, _) = claude_workflow_library();
    let preview = flatten_ok(&library.open(), "rust").preview();
    assert!(preview.starts_with("template rust\n"));
    assert!(preview
        .contains("claude/CLAUDE.md -> CLAUDE.md (markdown-merge, rendered) from claude-base"));
    assert!(preview.contains("rust/ci.yml -> .github/workflows/ci.yml (default) from rust"));
    assert!(preview.contains("variable lang = \"rust\""));
}

#[test]
fn a_link_cycle_is_refused_and_named() {
    let library = LibraryRepo::init();
    library.write(
        "local/templates/a/template.toml",
        b"[[entry]]\nlink = \"b\"\n",
    );
    library.write(
        "local/templates/b/template.toml",
        b"[[entry]]\nlink = \"a\"\n",
    );
    library.commit_all("cycle");
    let error = flatten(Library::of(&library.open()), "a").expect_err("cycle");
    assert!(matches!(error, LibraryError::Cycle { .. }));
    assert!(error.to_string().contains("a -> b -> a"), "{error}");
}

#[test]
fn a_self_link_is_a_cycle_too() {
    let library = LibraryRepo::init();
    library.write(
        "local/templates/a/template.toml",
        b"[[entry]]\nlink = \"a\"\n",
    );
    library.commit_all("cycle");
    assert!(matches!(
        flatten(Library::of(&library.open()), "a"),
        Err(LibraryError::Cycle { .. })
    ));
}

#[test]
fn a_root_template_name_that_leaves_the_section_is_refused_before_the_store_is_asked() {
    let (library, _) = claude_workflow_library();
    for name in [
        "../templates/rust",
        "/rust",
        "rust/",
        "a\\b",
        "ru\u{202e}st",
    ] {
        let error = flatten(Library::of(&library.open()), name).expect_err("refused");
        assert!(
            matches!(error, LibraryError::InvalidName { .. }),
            "{name:?}: {error}"
        );
    }
}

#[test]
fn the_fixture_fragment_is_the_committed_crlf_bytes() {
    let (library, _) = claude_workflow_library();
    use ctxm_core::library::LibraryStore;
    let bytes = library
        .open()
        .read_fragment("claude/CLAUDE.md")
        .expect("ok")
        .expect("there");
    assert_eq!(bytes, CLAUDE_FRAGMENT);
}
