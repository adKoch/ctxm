use super::TomlHandler;
use crate::handler::{Combination, FormatHandler, HandlerError, Warning, WarningKind};
use crate::merge::MergeOutcome;
use crate::strategy::Strategy;

fn combine(
    handler: &TomlHandler,
    existing: &str,
    fragment: &str,
    strategy: Option<Strategy>,
) -> Result<(String, Vec<Warning>), HandlerError> {
    let combination = Combination {
        target: "config.toml",
        existing: existing.as_bytes(),
        fragment: fragment.as_bytes(),
        strategy,
    };
    let combined = handler.combine(&combination)?;
    Ok((
        String::from_utf8(combined.content).unwrap(),
        combined.warnings,
    ))
}

const KEY_MERGE: Option<Strategy> = Some(Strategy::KeyMerge);

#[test]
fn a_target_without_strategy_is_key_merged() {
    let (content, warnings) =
        combine(&TomlHandler::new(), "[a]\nx = 1\n", "[a]\ny = 2\n", None).unwrap();
    assert_eq!(content, "[a]\nx = 1\ny = 2\n");
    assert!(warnings.is_empty());
}

#[test]
fn an_override_keeps_the_comment_beside_the_old_value() {
    let existing = "[a]\nx = 1 # tuned locally\n";
    let (content, _) = combine(
        &TomlHandler::overriding(),
        existing,
        "[a]\nx = 2\n",
        KEY_MERGE,
    )
    .unwrap();
    assert_eq!(content, "[a]\nx = 2 # tuned locally\n");
}

#[test]
fn an_array_of_tables_is_replaced_as_a_whole_when_overriding() {
    let existing = "[[bin]]\nname = \"a\"\n[[bin]]\nname = \"b\"\n";
    let fragment = "[[bin]]\nname = \"c\"\n";
    let (content, _) = combine(&TomlHandler::overriding(), existing, fragment, KEY_MERGE).unwrap();
    assert_eq!(content, "[[bin]]\nname = \"c\"\n");
}

#[test]
fn an_array_of_tables_of_the_file_is_kept_when_not_overriding() {
    let existing = "[[bin]]\nname = \"a\"\n";
    let (content, _) = combine(
        &TomlHandler::new(),
        existing,
        "[[bin]]\nname = \"c\"\n",
        KEY_MERGE,
    )
    .unwrap();
    assert_eq!(content, existing);
}

#[test]
fn invalid_toml_leaves_the_file_unchanged_with_a_warning() {
    let existing = "[a\nx = 1\n";
    let (content, warnings) =
        combine(&TomlHandler::new(), existing, "[a]\ny = 2\n", KEY_MERGE).unwrap();
    assert_eq!(content, existing);
    assert_eq!(warnings[0].kind, WarningKind::SkippedExisting);
}

#[test]
fn replace_writes_the_fragment_and_skip_if_exists_keeps_the_file() {
    let handler = TomlHandler::new();
    let replaced = combine(&handler, "a = 1\n", "b = 2\n", Some(Strategy::Replace)).unwrap();
    assert_eq!(replaced.0, "b = 2\n");
    let skipped = combine(&handler, "a = 1\n", "b = 2\n", Some(Strategy::SkipIfExists)).unwrap();
    assert_eq!(skipped.0, "a = 1\n");
}

#[test]
fn append_is_not_a_toml_strategy() {
    let error = combine(
        &TomlHandler::new(),
        "a = 1\n",
        "b = 2\n",
        Some(Strategy::Append),
    );
    assert_eq!(
        error.unwrap_err(),
        HandlerError::UnsupportedStrategy {
            handler: "toml",
            strategy: Strategy::Append
        }
    );
}

#[test]
fn a_merge_of_invalid_toml_falls_back_to_lines() {
    let outcome = TomlHandler::new().merge("[a\n", "[a\nx = 1\n", "[a\n");
    assert_eq!(outcome, MergeOutcome::Clean("[a\nx = 1\n".to_string()));
}

#[test]
fn a_key_removed_by_the_new_render_is_removed_when_the_file_did_not_change_it() {
    let outcome = TomlHandler::new().merge("a = 1\nb = 2\n", "a = 1\nb = 2\n", "a = 1\n");
    assert_eq!(outcome, MergeOutcome::Clean("a = 1\n".to_string()));
}
