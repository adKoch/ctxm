use super::TomlHandler;
use crate::handler::{Combination, Combined, FormatHandler, HandlerError, WarningKind};
use crate::merge::MergeOutcome;
use crate::strategy::Strategy;

const KEY_MERGE: Option<Strategy> = Some(Strategy::KeyMerge);

fn combination<'a>(
    strategy: Option<Strategy>,
    existing: &'a str,
    fragment: &'a str,
) -> Combination<'a> {
    Combination {
        target: "config.toml",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        strategy,
    }
}

fn combine(handler: &TomlHandler, combination: Combination) -> Result<Combined, HandlerError> {
    handler.combine(&combination)
}

fn text(combined: &Combined) -> &str {
    std::str::from_utf8(&combined.content).expect("toml result")
}

fn key_merged(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::new(),
        combination(KEY_MERGE, existing, fragment),
    )
    .expect("key-merge is supported")
}

fn overridden(existing: &str, fragment: &str) -> Combined {
    combine(
        &TomlHandler::overriding(),
        combination(KEY_MERGE, existing, fragment),
    )
    .expect("key-merge is supported")
}

#[test]
fn a_target_without_strategy_is_key_merged() {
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
    let combined = key_merged(existing, "[[bin]]\nname = \"c\"\n");
    assert_eq!(text(&combined), existing);
}

#[test]
fn invalid_toml_leaves_the_file_unchanged_with_a_warning() {
    let existing = "[a\nx = 1\n";
    let combined = key_merged(existing, "[a]\ny = 2\n");
    assert_eq!(text(&combined), existing);
    assert_eq!(combined.warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn replace_writes_the_fragment_and_skip_if_exists_keeps_the_file() {
    let handler = TomlHandler::new();
    let replace = combination(Some(Strategy::Replace), "a = 1\n", "b = 2\n");
    assert_eq!(text(&combine(&handler, replace).unwrap()), "b = 2\n");
    let skip = combination(Some(Strategy::SkipIfExists), "a = 1\n", "b = 2\n");
    assert_eq!(text(&combine(&handler, skip).unwrap()), "a = 1\n");
}

#[test]
fn append_is_not_a_toml_strategy() {
    let append = combination(Some(Strategy::Append), "a = 1\n", "b = 2\n");
    assert_eq!(
        combine(&TomlHandler::new(), append).unwrap_err(),
        HandlerError::UnsupportedStrategy {
            handler: "toml",
            strategy: Strategy::Append
        }
    );
}

#[test]
fn a_file_with_windows_line_endings_keeps_them_when_a_key_is_added() {
    let combined = key_merged("[a]\r\nx = 1\r\n\r\n[b]\r\nz = 3\r\n", "[a]\ny = 2\n");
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
