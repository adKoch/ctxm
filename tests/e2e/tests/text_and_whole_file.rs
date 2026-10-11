//! Plain text and whole-file handlers and the line-based 3-way merge (TSK-002).

use ctxm_core::{FormatHandler, MergeType, TextHandler, WarningKind, WholeFileHandler};
use ctxm_e2e::{clean, combine_bytes, combine_text, conflicted, content_of};

const GITIGNORE: &str = "target/\n*.log\n.env\n";

#[test]
fn append_puts_the_fragment_after_the_file() {
    let result = combine_text(
        &TextHandler::new(),
        GITIGNORE,
        "dist/\n",
        Some(MergeType::Append),
    );
    assert_eq!(result, "target/\n*.log\n.env\ndist/\n");
}

#[test]
fn append_after_a_file_without_final_newline_does_not_glue_lines() {
    let result = combine_text(&TextHandler::new(), "a\nb", "c\n", Some(MergeType::Append));
    assert_eq!(result, "a\nb\nc\n");
}

#[test]
fn prepend_puts_the_fragment_before_the_file() {
    let result = combine_text(
        &TextHandler::new(),
        GITIGNORE,
        "dist/\n",
        Some(MergeType::Prepend),
    );
    assert_eq!(result, "dist/\ntarget/\n*.log\n.env\n");
}

#[test]
fn replace_is_exactly_the_fragment() {
    let result = combine_text(
        &TextHandler::new(),
        GITIGNORE,
        "dist/\n",
        Some(MergeType::Replace),
    );
    assert_eq!(result, "dist/\n");
}

#[test]
fn skip_if_exists_keeps_the_file_and_warns_with_its_name() {
    let combined = combine_bytes(
        &TextHandler::new(),
        GITIGNORE.as_bytes(),
        b"dist/\n",
        Some(MergeType::SkipIfExists),
    );
    assert_eq!(content_of(&combined), GITIGNORE);
    assert_eq!(combined.warnings.len(), 1);
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
    assert!(combined.warnings[0].to_string().contains("target"));
}

#[test]
fn text_without_a_merge_type_is_never_overwritten() {
    let combined = combine_bytes(&TextHandler::new(), GITIGNORE.as_bytes(), b"x\n", None);
    assert_eq!(content_of(&combined), GITIGNORE);
    assert_eq!(combined.warnings.len(), 1);
}

#[test]
fn duplicate_skipping_adds_only_missing_lines_in_fragment_order() {
    let fragment = "dist/\n*.log\nnode_modules/\ntarget/\n.cache/\n";
    let handler = TextHandler::new();
    let result = combine_text(&handler, GITIGNORE, fragment, Some(MergeType::AppendUnique));
    assert_eq!(
        result,
        "target/\n*.log\n.env\ndist/\nnode_modules/\n.cache/\n"
    );
}

#[test]
fn duplicate_skipping_matches_across_crlf_and_lf_and_keeps_crlf_files_crlf() {
    let handler = TextHandler::new();
    let result = combine_text(
        &handler,
        "a\r\nb\r\n",
        "b\nc\n",
        Some(MergeType::AppendUnique),
    );
    assert!(result.starts_with("a\r\nb\r\n"));
    assert_eq!(result.matches('b').count(), 1);
    assert!(result.contains('c'));
}

#[test]
fn unknown_binary_file_without_a_merge_type_is_unchanged_and_warned() {
    let binary: &[u8] = &[0x89, b'P', b'N', b'G', 0, 0xff, 0xfe, 0x00, 0x80];
    let combined = combine_bytes(&WholeFileHandler, binary, b"new", None);
    assert_eq!(combined.content, binary);
    assert_eq!(
        combined.warnings[0].kind,
        WarningKind::SkippedWithoutMergeType
    );
    assert!(combined.warnings[0].to_string().contains("target"));
}

#[test]
fn whole_file_replace_writes_binary_bytes_exactly() {
    let replacement: &[u8] = &[0, 1, 2, 0xff, 0xfe, b'\r', b'\n', 0];
    let combined = combine_bytes(
        &WholeFileHandler,
        b"old",
        replacement,
        Some(MergeType::Replace),
    );
    assert_eq!(combined.content, replacement);
}

#[test]
fn whole_file_skip_if_exists_keeps_binary_bytes() {
    let binary: &[u8] = &[0xde, 0xad, 0, 0xbe, 0xef];
    let merge_type = Some(MergeType::SkipIfExists);
    let combined = combine_bytes(&WholeFileHandler, binary, b"x", merge_type);
    assert_eq!(combined.content, binary);
    assert_eq!(combined.warnings.len(), 1);
}

#[test]
fn whole_file_refuses_append_instead_of_corrupting() {
    let combination = ctxm_core::Combination {
        target: "logo.png",
        existing: &[0, 1],
        fragment: &[2],
        merge_type: Some(MergeType::Append),
    };
    assert!(WholeFileHandler.combine(&combination).is_err());
}

#[test]
fn update_keeps_local_edits_and_brings_new_lines() {
    let base = "one\ntwo\nthree\nfour\nfive\nsix\n";
    let ours = "one\nTWO local\nthree\nfour\nfive\nsix\n";
    let theirs = "one\ntwo\nthree\nfour\nfive\nsix\nseven\n";
    let merged = clean(TextHandler::new().merge(base, ours, theirs));
    assert_eq!(merged, "one\nTWO local\nthree\nfour\nfive\nsix\nseven\n");
}

#[test]
fn update_overlapping_edits_conflict_with_both_sides_present() {
    let base = "a\nshared\nz\n";
    let marked = conflicted(TextHandler::new().merge(base, "a\nmine\nz\n", "a\ntheirs\nz\n"));
    assert!(marked.contains("mine"));
    assert!(marked.contains("theirs"));
    assert!(marked.contains("<<<<<<<"));
}

#[test]
fn update_with_crlf_files_does_not_lose_local_edits() {
    let base = "a\r\nb\r\nc\r\nd\r\ne\r\n";
    let ours = "a\r\nB local\r\nc\r\nd\r\ne\r\n";
    let theirs = "a\r\nb\r\nc\r\nd\r\nE new\r\n";
    let merged = clean(TextHandler::new().merge(base, ours, theirs));
    assert!(merged.contains("B local") && merged.contains("E new"));
}
