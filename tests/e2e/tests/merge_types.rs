//! ADR-011 catalogue (TSK-005): every merge type does what its name says.

use ctxm_core::{MergeType, TextHandler, TomlHandler, WarningKind};
use ctxm_e2e::merge_support::{every_handler, markdown, try_combine, CLAUDE_MD};
use ctxm_e2e::{combine_bytes, combine_text, count};

#[test]
fn replace_writes_the_fragment_bytes_for_every_handler() {
    let binary: &[u8] = &[0x89, b'P', 0, 0xff, b'\r', b'\n', 0xe9];
    for handler in every_handler() {
        let result = try_combine(handler, b"old\r\n", binary, MergeType::Replace);
        assert_eq!(
            result.expect("replace is universal"),
            binary,
            "{}",
            handler.name()
        );
    }
}

#[test]
fn skip_if_exists_keeps_the_file_and_says_so_for_every_handler() {
    for handler in every_handler() {
        let combined = combine_bytes(handler, b"keep\xff", b"new", Some(MergeType::SkipIfExists));
        assert_eq!(combined.content, b"keep\xff", "{}", handler.name());
        assert_eq!(combined.warnings.len(), 1);
        assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
        assert_eq!(combined.warnings[0].target, "target");
    }
}

#[test]
fn append_adds_the_fragment_after_the_file_and_changes_nothing_else() {
    let result = combine_text(&TextHandler, "a\nb\n", "c\n", Some(MergeType::Append));
    assert_eq!(result, "a\nb\nc\n");
}

#[test]
fn prepend_adds_the_fragment_before_the_file_and_changes_nothing_else() {
    let result = combine_text(&TextHandler, "a\nb\n", "c\n", Some(MergeType::Prepend));
    assert_eq!(result, "c\na\nb\n");
}

#[test]
fn append_unique_adds_only_the_lines_the_file_lacks() {
    let result = combine_text(
        &TextHandler,
        "node_modules/\ntarget/\n",
        "target/\n.env\nnode_modules/\ndist/\n",
        Some(MergeType::AppendUnique),
    );
    assert_eq!(result, "node_modules/\ntarget/\n.env\ndist/\n");
}

#[test]
fn append_unique_with_nothing_new_leaves_the_bytes_alone() {
    let result = combine_text(
        &TextHandler,
        "a\nb",
        "b\na\n",
        Some(MergeType::AppendUnique),
    );
    assert_eq!(result, "a\nb");
}

#[test]
fn markdown_merge_adds_fragment_text_to_matching_sections_and_keeps_the_rest() {
    let fragment = "## Testing\n\nAlso run lints.\n\n## Release\n\nTag it.\n";
    let result = markdown(CLAUDE_MD, fragment, MergeType::MarkdownMerge);
    let position = |needle: &str| result.find(needle).expect(needle);
    assert!(position("Run tests.") < position("Also run lints."));
    assert!(position("Also run lints.") < position("### Slow"));
    assert!(result.contains("Nightly.") && result.contains("Be terse."));
    assert!(result.ends_with("## Release\n\nTag it.\n"));
    assert_eq!(count(&result, "## Testing"), 1);
}

#[test]
fn markdown_replace_replaces_a_section_with_its_subsections_and_adds_the_rest() {
    let fragment = "## Testing\n\nOnly this.\n\n## Release\n\nTag it.\n";
    let result = markdown(CLAUDE_MD, fragment, MergeType::MarkdownReplace);
    assert!(!result.contains("Run tests.") && !result.contains("### Slow"));
    assert!(!result.contains("Nightly."));
    assert!(result.contains("## Testing\n\nOnly this.\n"));
    assert!(result.ends_with("## Release\n\nTag it.\n"));
    let untouched_head = &CLAUDE_MD[..CLAUDE_MD.find("## Testing").expect("heading")];
    assert!(result.starts_with(untouched_head));
    assert!(result.contains("## Style\n\nBe terse.\n"));
}

#[test]
fn toml_merge_adds_missing_keys_and_the_files_values_win() {
    let existing = "# keep me\n[package]\nname = \"a\" # trailing\nversion = \"1\"\n";
    let fragment = "[package]\nversion = \"2\"\nedition = \"2021\"\n";
    let result = combine_text(&TomlHandler, existing, fragment, Some(MergeType::TomlMerge));
    assert!(result.starts_with("# keep me\n"));
    assert!(result.contains("version = \"1\"") && !result.contains("version = \"2\""));
    assert!(result.contains("name = \"a\" # trailing"));
    assert!(result.contains("edition = \"2021\""));
}

#[test]
fn toml_override_lets_the_fragments_values_win_and_keeps_other_keys() {
    let existing = "[package]\nname = \"a\"\nversion = \"1\"\n";
    let fragment = "[package]\nversion = \"2\"\n";
    let result = combine_text(
        &TomlHandler,
        existing,
        fragment,
        Some(MergeType::TomlOverride),
    );
    assert!(result.contains("version = \"2\"") && !result.contains("version = \"1\""));
    assert!(result.contains("name = \"a\""));
}
