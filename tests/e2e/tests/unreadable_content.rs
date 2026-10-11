//! Content a handler cannot read is reported as such and the file stays as it was (TSK-007, ADR-011).

use ctxm_core::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, MarkdownHandler,
    MergeType, TomlHandler, WarningKind,
};

const VALID_TOML: &[u8] = b"[package]\nname = \"a\"\n";
const UNCLOSED_TOML: &[u8] = b"[package\nname = \"a\"\n";
const LATIN_ONE_MARKDOWN: &[u8] = b"## Caf\xe9\n\ntext\n";
const VALID_MARKDOWN: &[u8] = b"## A\n\nx\n";

fn combine(
    handler: &dyn FormatHandler,
    existing: &[u8],
    fragment: &[u8],
    merge_type: Option<MergeType>,
) -> Combined {
    let combination = Combination {
        target: "config/app.toml",
        existing,
        fragment,
        merge_type,
    };
    handler.combine(&combination).expect("supported merge type")
}

fn assert_unreadable(
    combined: &Combined,
    existing: &[u8],
    source: ContentSource,
    problem: ContentProblem,
) {
    assert_eq!(combined.content, existing, "the file must stay as it was");
    assert_eq!(combined.warnings.len(), 1);
    let warning = &combined.warnings[0];
    assert_eq!(warning.target, "config/app.toml");
    assert_eq!(warning.kind, WarningKind::Unreadable { source, problem });
    let shown = warning.to_string();
    assert!(!shown.contains("already exists"), "wrong reason: {shown}");
}

#[test]
fn an_invalid_toml_file_is_reported_as_invalid_for_both_toml_merge_types() {
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let combined = combine(&TomlHandler, UNCLOSED_TOML, VALID_TOML, Some(merge_type));
        assert_unreadable(
            &combined,
            UNCLOSED_TOML,
            ContentSource::Existing,
            ContentProblem::InvalidToml,
        );
        let shown = combined.warnings[0].to_string();
        assert!(
            shown.contains("config/app.toml") && shown.contains("invalid TOML"),
            "{shown}"
        );
    }
}

#[test]
fn an_invalid_toml_fragment_is_reported_as_invalid_for_both_toml_merge_types() {
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let combined = combine(&TomlHandler, VALID_TOML, UNCLOSED_TOML, Some(merge_type));
        assert_unreadable(
            &combined,
            VALID_TOML,
            ContentSource::Fragment,
            ContentProblem::InvalidToml,
        );
        assert!(combined.warnings[0].to_string().contains("fragment"));
    }
}

#[test]
fn invalid_toml_with_no_merge_type_is_not_called_a_skip_because_it_exists() {
    let combined = combine(&TomlHandler, UNCLOSED_TOML, VALID_TOML, None);
    assert_unreadable(
        &combined,
        UNCLOSED_TOML,
        ContentSource::Existing,
        ContentProblem::InvalidToml,
    );
}

#[test]
fn non_utf8_markdown_is_never_merged_by_appending() {
    for merge_type in [MergeType::MarkdownMerge, MergeType::MarkdownReplace] {
        let existing = combine(
            &MarkdownHandler,
            LATIN_ONE_MARKDOWN,
            VALID_MARKDOWN,
            Some(merge_type),
        );
        assert_unreadable(
            &existing,
            LATIN_ONE_MARKDOWN,
            ContentSource::Existing,
            ContentProblem::NotUtf8Text,
        );
        let fragment = combine(
            &MarkdownHandler,
            VALID_MARKDOWN,
            LATIN_ONE_MARKDOWN,
            Some(merge_type),
        );
        assert_unreadable(
            &fragment,
            VALID_MARKDOWN,
            ContentSource::Fragment,
            ContentProblem::NotUtf8Text,
        );
        assert!(fragment.warnings[0]
            .to_string()
            .contains("cannot be read as text"));
    }
}

#[test]
fn non_utf8_markdown_with_a_bom_and_crlf_is_still_left_alone() {
    let existing: &[u8] = b"\xef\xbb\xbf## A\r\n\xe9\r\n";
    let combined = combine(&MarkdownHandler, existing, VALID_MARKDOWN, None);
    assert_unreadable(
        &combined,
        existing,
        ContentSource::Existing,
        ContentProblem::NotUtf8Text,
    );
}

#[test]
fn replace_and_skip_still_work_on_unreadable_content() {
    let replaced = combine(
        &TomlHandler,
        UNCLOSED_TOML,
        VALID_TOML,
        Some(MergeType::Replace),
    );
    assert_eq!(replaced.content, VALID_TOML);
    assert!(replaced.warnings.is_empty());
    let skipped = combine(
        &MarkdownHandler,
        LATIN_ONE_MARKDOWN,
        VALID_MARKDOWN,
        Some(MergeType::SkipIfExists),
    );
    assert_eq!(skipped.content, LATIN_ONE_MARKDOWN);
    assert_eq!(skipped.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn valid_content_produces_no_warning() {
    let combined = combine(
        &TomlHandler,
        VALID_TOML,
        b"[package]\nversion = \"1\"\n",
        Some(MergeType::TomlMerge),
    );
    assert!(combined.warnings.is_empty());
}
