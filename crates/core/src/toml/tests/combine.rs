use super::*;

#[test]
fn a_target_without_a_merge_type_is_merged() {
    let combined = combine(
        &TomlHandler::new(),
        combination(None, "[a]\nx = 1\n", "[a]\ny = 2\n"),
    )
    .unwrap();
    assert_eq!(text(&combined), "[a]\nx = 1\ny = 2\n");
    assert!(combined.warnings.is_empty());
}

#[test]
fn an_override_keeps_the_comment_beside_the_old_value() {
    let combined = overridden("[a]\nx = 1 # tuned locally\n", "[a]\nx = 2\n");
    assert_eq!(text(&combined), "[a]\nx = 2 # tuned locally\n");
}

#[test]
fn an_array_of_tables_is_replaced_as_a_whole_when_overriding() {
    let existing = "[[bin]]\nname = \"a\"\n[[bin]]\nname = \"b\"\n";
    let combined = overridden(existing, "[[bin]]\nname = \"c\"\n");
    assert_eq!(text(&combined), "[[bin]]\nname = \"c\"\n");
}

#[test]
fn an_array_of_tables_of_the_file_is_kept_when_not_overriding() {
    let existing = "[[bin]]\nname = \"a\"\n";
    let combined = merged(existing, "[[bin]]\nname = \"c\"\n");
    assert_eq!(text(&combined), existing);
}

#[test]
fn replace_writes_the_fragment_and_skip_if_exists_keeps_the_file() {
    let handler = TomlHandler::new();
    let replace = combination(Some(MergeType::Replace), "a = 1\n", "b = 2\n");
    assert_eq!(text(&combine(&handler, replace).unwrap()), "b = 2\n");
    let skip = combination(Some(MergeType::SkipIfExists), "a = 1\n", "b = 2\n");
    assert_eq!(text(&combine(&handler, skip).unwrap()), "a = 1\n");
}

#[test]
fn markdown_merge_is_refused_and_no_content_is_produced() {
    let given = combination(Some(MergeType::MarkdownMerge), "a = 1\n", "b = 2\n");
    assert_eq!(
        combine(&TomlHandler::new(), given).unwrap_err(),
        HandlerError::UnsupportedMergeType {
            target: "config.toml".to_string(),
            handler: "toml",
            merge_type: MergeType::MarkdownMerge
        }
    );
}

#[test]
fn a_file_with_windows_line_endings_keeps_them_when_a_key_is_added() {
    let combined = merged("[a]\r\nx = 1\r\n\r\n[b]\r\nz = 3\r\n", "[a]\ny = 2\n");
    assert_eq!(
        text(&combined),
        "[a]\r\nx = 1\r\ny = 2\r\n\r\n[b]\r\nz = 3\r\n"
    );
}
