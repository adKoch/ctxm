use super::TomlHandler;
use crate::handler::{
    Combination, Combined, ContentProblem, ContentSource, FormatHandler, HandlerError, WarningKind,
};
use crate::merge::MergeOutcome;
use crate::merge_type::MergeType;

const TOML_MERGE: Option<MergeType> = Some(MergeType::TomlMerge);

fn combination<'a>(
    merge_type: Option<MergeType>,
    existing: &'a str,
    fragment: &'a str,
) -> Combination<'a> {
    Combination {
        target: "config.toml",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        merge_type,
    }
}

fn combine(handler: &TomlHandler, combination: Combination) -> Result<Combined, HandlerError> {
    handler.combine(&combination)
}

fn text(combined: &Combined) -> &str {
    std::str::from_utf8(&combined.content).expect("toml result")
}

fn merged(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::new(),
        combination(TOML_MERGE, existing, fragment),
    )
    .expect("toml-merge is supported")
}

fn overridden(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::new(),
        combination(Some(MergeType::TomlOverride), existing, fragment),
    )
    .expect("toml-override is supported")
}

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

fn unreadable(source: ContentSource) -> WarningKind {
    WarningKind::Unreadable {
        source,
        problem: ContentProblem::InvalidToml,
    }
}

#[test]
fn an_invalid_file_is_left_unchanged_and_reported_as_invalid_toml() {
    let existing = "[a\nx = 1\n";
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let given = combination(Some(merge_type), existing, "[a]\ny = 2\n");
        let combined = combine(&TomlHandler::new(), given).unwrap();
        assert_eq!(text(&combined), existing);
        assert_eq!(
            combined.warnings[0].kind,
            unreadable(ContentSource::Existing)
        );
        assert_eq!(combined.warnings[0].target, "config.toml");
    }
}

#[test]
fn an_invalid_fragment_is_left_out_and_reported_as_invalid_toml() {
    let existing = "[a]\nx = 1\n";
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let given = combination(Some(merge_type), existing, "[a\ny = 2\n");
        let combined = combine(&TomlHandler::new(), given).unwrap();
        assert_eq!(text(&combined), existing);
        assert_eq!(
            combined.warnings[0].kind,
            unreadable(ContentSource::Fragment)
        );
    }
}

#[test]
fn a_file_that_is_not_utf8_counts_as_invalid_toml() {
    let given = Combination {
        existing: b"a = \"caf\xe9\"\n",
        ..combination(TOML_MERGE, "", "b = 1\n")
    };
    let combined = TomlHandler::new().combine(&given).unwrap();
    assert_eq!(combined.content, b"a = \"caf\xe9\"\n");
    assert_eq!(
        combined.warnings[0].kind,
        unreadable(ContentSource::Existing)
    );
}

#[test]
fn the_report_says_invalid_toml_and_never_that_the_file_exists() {
    let combined = merged("[a\n", "[a]\ny = 2\n");
    let message = combined.warnings[0].to_string();
    assert!(message.contains("config.toml") && message.contains("invalid TOML"));
    assert!(!message.contains("already exists"));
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

fn merge(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    TomlHandler::new().merge(base, ours, theirs)
}

#[test]
fn a_merge_of_invalid_toml_falls_back_to_lines() {
    let outcome = merge("[a\n", "[a\nx = 1\n", "[a\n");
    assert_eq!(outcome, MergeOutcome::Clean("[a\nx = 1\n".to_string()));
}

#[test]
fn a_key_removed_by_the_new_render_is_removed_when_the_file_did_not_change_it() {
    let outcome = merge("a = 1\nb = 2\n", "a = 1\nb = 2\n", "a = 1\n");
    assert_eq!(outcome, MergeOutcome::Clean("a = 1\n".to_string()));
}

#[test]
fn an_update_of_a_file_with_windows_line_endings_keeps_them() {
    let outcome = merge(
        "x = 1\r\ny = 1\r\n",
        "x = 2\r\ny = 1\r\n",
        "x = 1\r\ny = 3\r\n",
    );
    assert_eq!(
        outcome,
        MergeOutcome::Clean("x = 2\r\ny = 3\r\n".to_string())
    );
}

#[test]
fn a_conflict_in_a_dotted_key_names_the_whole_key() {
    let outcome = merge("a.b = 1\n", "a.b = 2\n", "a.b = 3\n");
    let marked =
        "<<<<<<< ours\na.b = 2\n||||||| original\na.b = 1\n=======\na.b = 3\n>>>>>>> theirs\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.to_string()));
}

#[test]
fn a_line_that_looks_like_the_conflict_placeholder_is_left_alone() {
    let ours = "n = \"ctxm-conflict-0\"\nx = 2\n";
    let outcome = merge(
        "n = \"ctxm-conflict-0\"\nx = 1\n",
        ours,
        "n = \"ctxm-conflict-0\"\nx = 3\n",
    );
    let MergeOutcome::Conflicted(marked) = outcome else {
        panic!("expected a conflict");
    };
    assert!(marked.starts_with("n = \"ctxm-conflict-0\"\n<<<<<<< ours\nx = 2\n"));
}

#[test]
fn a_conflict_that_is_not_a_plain_value_is_marked_by_lines() {
    let outcome = merge("[x]\nk = 1\n", "[x]\nk = 2\n", "x = 5\n");
    assert!(matches!(outcome, MergeOutcome::Conflicted(_)));
}
