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
    assert_eq!(text(&combined), "b\r\nd\r\na\nc\r\n");
}

#[test]
fn a_markdown_merge_type_is_refused_and_the_error_names_target_and_type() {
    let given = combination(Some(MergeType::MarkdownMerge), "a\n", "b\n");
    let error = TextHandler::new().combine(&given).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("notes.txt") && message.contains("markdown-merge"));
}
