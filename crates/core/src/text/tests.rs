use super::*;

fn combine(
    handler: &TextHandler,
    strategy: Option<Strategy>,
    existing: &str,
    fragment: &str,
) -> Combined {
    let combination = Combination {
        target: "notes.txt",
        existing,
        fragment,
        strategy,
    };
    handler
        .combine(&combination)
        .expect("text supports every strategy")
}

#[test]
fn append_adds_the_fragment_after_the_file() {
    let combined = combine(&TextHandler::new(), Some(Strategy::Append), "a\n", "b\n");
    assert_eq!(combined.content, "a\nb\n");
}

#[test]
fn append_separates_a_file_without_a_final_line_break() {
    let combined = combine(&TextHandler::new(), Some(Strategy::Append), "a", "b\n");
    assert_eq!(combined.content, "a\nb\n");
}

#[test]
fn prepend_adds_the_fragment_before_the_file() {
    let combined = combine(&TextHandler::new(), Some(Strategy::Prepend), "a\n", "b\n");
    assert_eq!(combined.content, "b\na\n");
}

#[test]
fn replace_gives_the_fragment_without_a_warning() {
    let combined = combine(&TextHandler::new(), Some(Strategy::Replace), "a\n", "b\n");
    assert_eq!(
        (combined.content.as_str(), combined.warnings.len()),
        ("b\n", 0)
    );
}

#[test]
fn skip_if_exists_keeps_the_file_and_warns() {
    let combined = combine(
        &TextHandler::new(),
        Some(Strategy::SkipIfExists),
        "a\n",
        "b\n",
    );
    assert_eq!(combined.content, "a\n");
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn no_strategy_keeps_the_file_and_the_warning_names_it() {
    let combined = combine(&TextHandler::new(), None, "a\n", "b\n");
    assert_eq!(combined.content, "a\n");
    assert!(combined.warnings[0].to_string().contains("notes.txt"));
}

#[test]
fn duplicate_skipping_adds_only_missing_lines_in_fragment_order() {
    let handler = TextHandler::skipping_duplicate_lines();
    let combined = combine(&handler, Some(Strategy::Append), "b\nd\n", "a\nb\nc\nd\n");
    assert_eq!(combined.content, "b\nd\na\nc\n");
}
