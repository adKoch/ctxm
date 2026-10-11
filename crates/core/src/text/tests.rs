use super::*;

fn combination<'a>(
    merge_type: Option<MergeType>,
    existing: &'a str,
    fragment: &'a str,
) -> Combination<'a> {
    Combination {
        target: "notes.txt",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        merge_type,
    }
}

fn text(combined: &Combined) -> &str {
    std::str::from_utf8(&combined.content).expect("text result")
}

fn combine_with(merge_type: Option<MergeType>, existing: &str, fragment: &str) -> Combined {
    TextHandler::new()
        .combine(&combination(merge_type, existing, fragment))
        .expect("text supports the merge type")
}

#[test]
fn append_adds_the_fragment_after_the_file() {
    let combined = combine_with(Some(MergeType::Append), "a\n", "b\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn append_separates_a_file_without_a_final_line_break() {
    let combined = combine_with(Some(MergeType::Append), "a", "b\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn append_keeps_lines_the_file_already_has() {
    let combined = combine_with(Some(MergeType::Append), "a\n", "a\nb\n");
    assert_eq!(text(&combined), "a\na\nb\n");
}

#[test]
fn prepend_adds_the_fragment_before_the_file() {
    let combined = combine_with(Some(MergeType::Prepend), "a\n", "b\n");
    assert_eq!(text(&combined), "b\na\n");
}

#[test]
fn replace_gives_the_fragment_without_a_warning() {
    let combined = combine_with(Some(MergeType::Replace), "a\n", "b\n");
    assert_eq!((text(&combined), combined.warnings.len()), ("b\n", 0));
}

#[test]
fn skip_if_exists_keeps_the_file_and_warns() {
    let combined = combine_with(Some(MergeType::SkipIfExists), "a\n", "b\n");
    assert_eq!(text(&combined), "a\n");
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn no_merge_type_keeps_the_file_and_the_warning_names_it() {
    let combined = combine_with(None, "a\n", "b\n");
    assert_eq!(text(&combined), "a\n");
    assert!(combined.warnings[0].to_string().contains("notes.txt"));
}

#[test]
fn append_unique_adds_only_missing_lines_in_fragment_order() {
    let combined = combine_with(Some(MergeType::AppendUnique), "b\nd\n", "a\nb\nc\nd\n");
    assert_eq!(text(&combined), "b\nd\na\nc\n");
}

#[test]
fn append_unique_ignores_the_line_ending_style() {
    let combined = combine_with(
        Some(MergeType::AppendUnique),
        "b\r\nd\r\n",
        "a\nb\nc\r\nd\r\n",
    );
    assert_eq!(text(&combined), "b\r\nd\r\na\r\nc\r\n");
}

#[test]
fn append_writes_an_lf_fragment_with_the_crlf_of_the_file() {
    let combined = combine_with(Some(MergeType::Append), "a\r\n", "b\nc\n");
    assert_eq!(text(&combined), "a\r\nb\r\nc\r\n");
}

#[test]
fn append_separates_a_crlf_file_without_a_final_line_break_with_crlf() {
    let combined = combine_with(Some(MergeType::Append), "a\r\nb", "c\n");
    assert_eq!(text(&combined), "a\r\nb\r\nc\r\n");
}

#[test]
fn prepend_writes_a_crlf_fragment_with_the_lf_of_the_file() {
    let combined = combine_with(Some(MergeType::Prepend), "a\n", "b\r\nc\r\n");
    assert_eq!(text(&combined), "b\nc\na\n");
}

#[test]
fn a_file_without_a_line_break_takes_the_style_of_the_fragment() {
    let combined = combine_with(Some(MergeType::Append), "a", "b\r\n");
    assert_eq!(text(&combined), "a\r\nb\r\n");
}

#[test]
fn a_mixed_file_keeps_the_style_of_its_first_line_break() {
    let combined = combine_with(Some(MergeType::Append), "a\r\nb\n", "c\n");
    assert_eq!(text(&combined), "a\r\nb\nc\r\n");
}

#[test]
fn a_trailing_lone_cr_is_completed_not_doubled_by_the_crlf_separator() {
    let appended = combine_with(Some(MergeType::Append), "a\r", "b\r\n");
    assert_eq!(text(&appended), "a\r\nb\r\n");
    let prepended = combine_with(Some(MergeType::Prepend), "a\r\n", "c\r");
    assert_eq!(text(&prepended), "c\r\na\r\n");
}

#[test]
fn append_drops_the_fragment_bom() {
    let combined = combine_with(Some(MergeType::Append), "a\n", "\u{feff}b\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn append_unique_drops_the_fragment_bom() {
    let combined = combine_with(Some(MergeType::AppendUnique), "a\n", "\u{feff}a\nb\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn prepend_drops_the_fragment_bom_and_keeps_the_file_bom_first() {
    let plain = combine_with(Some(MergeType::Prepend), "a\n", "\u{feff}b\n");
    assert_eq!(text(&plain), "b\na\n");
    let marked = combine_with(Some(MergeType::Prepend), "\u{feff}a\n", "\u{feff}b\n");
    assert_eq!(text(&marked), "\u{feff}b\na\n");
}

#[test]
fn append_unique_matches_the_first_line_of_a_file_with_a_bom() {
    for file in ["\u{feff}a\n", "\u{feff}a"] {
        let combined = combine_with(Some(MergeType::AppendUnique), file, "\u{feff}a\n");
        assert_eq!(text(&combined), file);
    }
    let crlf = combine_with(
        Some(MergeType::AppendUnique),
        "\u{feff}a\r\nb\r\n",
        "\u{feff}a\nc\n",
    );
    assert_eq!(text(&crlf), "\u{feff}a\r\nb\r\nc\r\n");
}

#[test]
fn replace_with_a_bom_keeps_the_fragment_bytes() {
    let combined = combine_with(Some(MergeType::Replace), "a\n", "\u{feff}b\n");
    assert_eq!(text(&combined), "\u{feff}b\n");
}

#[test]
fn replace_keeps_the_fragment_bytes() {
    let combined = combine_with(Some(MergeType::Replace), "a\r\n", "b\nc\n");
    assert_eq!(text(&combined), "b\nc\n");
}

#[test]
fn a_markdown_merge_type_is_refused_and_the_error_names_target_and_type() {
    let given = combination(Some(MergeType::MarkdownMerge), "a\n", "b\n");
    let error = TextHandler::new().combine(&given).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("notes.txt") && message.contains("markdown-merge"));
}

#[test]
fn a_file_holding_only_a_bom_is_empty_in_substance_for_append_and_append_unique() {
    for merge_type in [MergeType::Append, MergeType::AppendUnique] {
        let combined = combine_with(Some(merge_type), "\u{feff}", "b\n");
        assert_eq!(text(&combined), "\u{feff}b\n", "{merge_type:?}");
    }
}
