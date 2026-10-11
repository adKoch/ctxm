use super::*;

fn combination<'a>(
    strategy: Option<Strategy>,
    existing: &'a str,
    fragment: &'a str,
) -> Combination<'a> {
    Combination {
        target: "notes.txt",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        strategy,
    }
}

fn combine(handler: &TextHandler, combination: Combination) -> Combined {
    handler
        .combine(&combination)
        .expect("text supports every strategy")
}

fn text(combined: &Combined) -> &str {
    std::str::from_utf8(&combined.content).expect("text result")
}

fn combine_with(strategy: Option<Strategy>, existing: &str, fragment: &str) -> Combined {
    combine(
        &TextHandler::new(),
        combination(strategy, existing, fragment),
    )
}

#[test]
fn append_adds_the_fragment_after_the_file() {
    let combined = combine_with(Some(Strategy::Append), "a\n", "b\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn append_separates_a_file_without_a_final_line_break() {
    let combined = combine_with(Some(Strategy::Append), "a", "b\n");
    assert_eq!(text(&combined), "a\nb\n");
}

#[test]
fn prepend_adds_the_fragment_before_the_file() {
    let combined = combine_with(Some(Strategy::Prepend), "a\n", "b\n");
    assert_eq!(text(&combined), "b\na\n");
}

#[test]
fn replace_gives_the_fragment_without_a_warning() {
    let combined = combine_with(Some(Strategy::Replace), "a\n", "b\n");
    assert_eq!((text(&combined), combined.warnings.len()), ("b\n", 0));
}

#[test]
fn skip_if_exists_keeps_the_file_and_warns() {
    let combined = combine_with(Some(Strategy::SkipIfExists), "a\n", "b\n");
    assert_eq!(text(&combined), "a\n");
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn no_strategy_keeps_the_file_and_the_warning_names_it() {
    let combined = combine_with(None, "a\n", "b\n");
    assert_eq!(text(&combined), "a\n");
    assert!(combined.warnings[0].to_string().contains("notes.txt"));
}

#[test]
fn duplicate_skipping_adds_only_missing_lines_in_fragment_order() {
    let handler = TextHandler::skipping_duplicate_lines();
    let given = combination(Some(Strategy::Append), "b\nd\n", "a\nb\nc\nd\n");
    assert_eq!(text(&combine(&handler, given)), "b\nd\na\nc\n");
}

#[test]
fn duplicate_skipping_ignores_the_line_ending_style() {
    let handler = TextHandler::skipping_duplicate_lines();
    let given = combination(Some(Strategy::Append), "b\r\nd\r\n", "a\nb\nc\r\nd\r\n");
    assert_eq!(text(&combine(&handler, given)), "b\r\nd\r\na\nc\r\n");
}
