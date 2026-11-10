//! Merge types outside a format are refused, a marker line is text, and fragments apply in order (TSK-005, ADR-011).

use ctxm_core::{
    FormatHandler, JsonHandler, MarkdownHandler, MergeType, TextHandler, TomlHandler,
    WholeFileHandler,
};
use ctxm_e2e::merge_support::{markdown, try_combine, CLAUDE_MD};

#[test]
fn a_merge_type_the_format_does_not_support_is_refused_naming_target_and_type() {
    let existing = b"[a]\nx = 1\n";
    let error = try_combine(&TomlHandler, existing, b"## H\n", MergeType::MarkdownMerge)
        .expect_err("toml cannot markdown-merge");
    let message = error.to_string();
    assert!(
        message.contains("CLAUDE.md") && message.contains("markdown-merge"),
        "{message}"
    );
}

#[test]
fn every_handler_refuses_exactly_the_merge_types_outside_its_format() {
    let all = [
        MergeType::Replace,
        MergeType::SkipIfExists,
        MergeType::Append,
        MergeType::Prepend,
        MergeType::AppendUnique,
        MergeType::MarkdownMerge,
        MergeType::MarkdownReplace,
        MergeType::TomlMerge,
        MergeType::TomlOverride,
        MergeType::JsonMerge,
        MergeType::JsonOverride,
    ];
    let own: [(&dyn FormatHandler, &[MergeType]); 5] = [
        (
            &TextHandler,
            &[
                MergeType::Append,
                MergeType::Prepend,
                MergeType::AppendUnique,
            ],
        ),
        (
            &MarkdownHandler,
            &[MergeType::MarkdownMerge, MergeType::MarkdownReplace],
        ),
        (
            &TomlHandler,
            &[MergeType::TomlMerge, MergeType::TomlOverride],
        ),
        (
            &JsonHandler,
            &[MergeType::JsonMerge, MergeType::JsonOverride],
        ),
        (&WholeFileHandler, &[]),
    ];
    for (handler, supported) in own {
        for merge_type in all {
            let universal = matches!(merge_type, MergeType::Replace | MergeType::SkipIfExists);
            let result = try_combine(handler, b"[a]\nx = 1\n", b"[a]\ny = 2\n", merge_type);
            let expected = universal || supported.contains(&merge_type);
            assert_eq!(
                result.is_ok(),
                expected,
                "{} with {merge_type}",
                handler.name()
            );
        }
    }
}

#[test]
fn a_replace_marker_line_is_ordinary_text() {
    let fragment = "## Testing\n<!-- ctxm:replace -->\nExtra.\n";
    let result = markdown(CLAUDE_MD, fragment, MergeType::MarkdownMerge);
    assert!(result.contains("<!-- ctxm:replace -->\nExtra."));
    assert!(result.contains("Run tests.") && result.contains("Nightly."));
}

#[test]
fn a_marker_already_in_the_file_selects_nothing() {
    let existing = "## Testing\n\nold\n<!-- ctxm:replace -->\n";
    let result = markdown(existing, "## Testing\n\nPlain.\n", MergeType::MarkdownMerge);
    assert!(result.contains("old\n<!-- ctxm:replace -->") && result.contains("Plain."));
}

#[test]
fn two_fragments_for_one_target_apply_in_order() {
    let first = "## Testing\n\nAdded by A.\n\n## Style\n\nA style.\n";
    let second = "## Testing\n\nOnly B.\n";
    let after_a = markdown(CLAUDE_MD, first, MergeType::MarkdownMerge);
    let result = markdown(&after_a, second, MergeType::MarkdownReplace);
    assert!(
        result.contains("A style."),
        "A's additions outside B's sections stay"
    );
    assert!(result.contains("## Testing\n\nOnly B.\n"));
    assert!(!result.contains("Added by A.") && !result.contains("Nightly."));
}
