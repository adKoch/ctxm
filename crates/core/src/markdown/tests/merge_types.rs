use super::*;

#[test]
fn replace_acts_on_the_whole_text() {
    let merged = combine_with(Some(MergeType::Replace), b"## A\nold\n", b"## B\n");
    assert_eq!(merged, "## B\n");
}

#[test]
fn a_toml_merge_type_is_refused_and_the_error_names_target_and_type() {
    let given = Combination {
        target: "CLAUDE.md",
        existing: b"## A\n",
        fragment: b"## B\n",
        merge_type: Some(MergeType::TomlMerge),
    };
    let message = MarkdownHandler.combine(&given).unwrap_err().to_string();
    assert!(message.contains("CLAUDE.md") && message.contains("toml-merge"));
}

#[test]
fn text_that_is_not_utf8_is_appended_unread() {
    let combination = Combination {
        target: "CLAUDE.md",
        existing: b"## A\n\xff\n",
        fragment: b"## B\n",
        merge_type: None,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    assert_eq!(combined.content, b"## A\n\xff\n## B\n");
}
