use super::*;

const LATIN1_E_ACUTE: &[u8] = b"caf\xe9\n";

fn combined(merge_type: MergeType, existing: &[u8], fragment: &[u8]) -> Combined {
    let combination = Combination {
        target: "CLAUDE.md",
        existing,
        fragment,
        merge_type: Some(merge_type),
    };
    MarkdownHandler.combine(&combination).expect("combines")
}

fn assert_unreadable(combined: &Combined, existing: &[u8], source: ContentSource) {
    assert_eq!(combined.content, existing);
    let expected = WarningKind::Unreadable {
        source,
        problem: ContentProblem::NotUtf8Text,
    };
    assert_eq!(combined.warnings.len(), 1);
    assert_eq!(combined.warnings[0].kind, expected);
    assert_eq!(combined.warnings[0].target, "CLAUDE.md");
}

#[test]
fn a_file_that_is_not_utf8_is_left_unchanged_by_both_markdown_merge_types() {
    let existing = [b"## A\n".as_slice(), LATIN1_E_ACUTE].concat();
    for merge_type in [MergeType::MarkdownMerge, MergeType::MarkdownReplace] {
        let result = combined(merge_type, &existing, b"## B\n");
        assert_unreadable(&result, &existing, ContentSource::Existing);
    }
}

#[test]
fn a_fragment_that_is_not_utf8_is_left_out_by_both_markdown_merge_types() {
    let fragment = [b"## B\n".as_slice(), LATIN1_E_ACUTE].concat();
    for merge_type in [MergeType::MarkdownMerge, MergeType::MarkdownReplace] {
        let result = combined(merge_type, b"## A\n", &fragment);
        assert_unreadable(&result, b"## A\n", ContentSource::Fragment);
    }
}

#[test]
fn no_merge_type_defaults_to_markdown_merge_and_reports_the_same_way() {
    let combination = Combination {
        target: "CLAUDE.md",
        existing: LATIN1_E_ACUTE,
        fragment: b"## B\n",
        merge_type: None,
    };
    let result = MarkdownHandler.combine(&combination).expect("combines");
    assert_unreadable(&result, LATIN1_E_ACUTE, ContentSource::Existing);
}

#[test]
fn the_report_gives_the_real_reason_not_that_the_file_exists() {
    let result = combined(MergeType::MarkdownMerge, LATIN1_E_ACUTE, b"## B\n");
    let message = result.warnings[0].to_string();
    assert!(message.contains("CLAUDE.md") && message.contains("cannot be read as text"));
    assert!(!message.contains("already exists"));
}

#[test]
fn replace_and_skip_if_exists_still_act_on_bytes() {
    let replaced = combined(MergeType::Replace, LATIN1_E_ACUTE, b"## B\n");
    assert_eq!(replaced.content, b"## B\n");
    let skipped = combined(MergeType::SkipIfExists, LATIN1_E_ACUTE, b"## B\n");
    assert_eq!(skipped.content, LATIN1_E_ACUTE);
}
