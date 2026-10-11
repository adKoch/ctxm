//! The lock format: what it holds, that it reads back, and that it is readable by hand.

use super::applied_history;
use crate::history::{parse_lock, render_lock, HistoryError};

#[test]
fn a_saved_lock_reads_back_as_the_same_history() {
    let history = applied_history();

    let text = render_lock(&history).unwrap();

    assert_eq!(parse_lock(&text).unwrap(), history);
}

const EXPECTED_LOCK: &str = r#"version = 2

[values]
lang = "go"

[[templates]]
name = "go"
source = "local"
commit = "c0ffee1"

[[files]]
path = ".claude/settings.json"
template = "go"
merge_type = "toml-merge"
executable = true
base = false

[[files]]
path = "CLAUDE.md"
template = "go"
merge_type = "markdown-merge"
executable = false
base = true
"#;

#[test]
fn the_lock_holds_template_pin_values_and_files_with_merge_type_and_executable_flag() {
    let mut history = applied_history();
    history.files[0].executable = true;

    let text = render_lock(&history).unwrap();

    assert_eq!(text, EXPECTED_LOCK);
}

#[test]
fn a_newer_lock_that_adds_keys_is_reported_as_a_newer_version() {
    let text = "version = 3\nnewthing = true\n";

    assert_eq!(
        parse_lock(text).unwrap_err(),
        HistoryError::UnsupportedVersion(3)
    );
}

#[test]
fn a_hostile_key_with_an_escape_sequence_is_printed_escaped() {
    let text = "version = 1\n\"\\u001b[2J\\u001b[31mFAKE\" = 1\n";

    let message = parse_lock(text).unwrap_err().to_string();

    assert!(!message.contains('\u{1b}'), "raw ESC in: {message:?}");
    assert!(message.contains("FAKE"));
}

#[test]
fn files_and_templates_are_saved_in_sorted_order() {
    let mut history = applied_history();
    history.files.reverse();

    let text = render_lock(&history).unwrap();

    assert_eq!(parse_lock(&text).unwrap(), applied_history());
}

#[test]
fn a_lock_of_a_newer_format_version_is_refused() {
    let text = render_lock(&applied_history()).unwrap();

    let error = parse_lock(&text.replace("version = 2", "version = 3")).unwrap_err();

    assert_eq!(error, HistoryError::UnsupportedVersion(3));
}

#[test]
fn a_lock_with_an_unknown_key_is_refused_with_its_line() {
    let error = parse_lock("version = 1\nsurprise = true\n").unwrap_err();

    assert!(matches!(&error, HistoryError::Unreadable(m) if m.starts_with("line 2:")));
}

#[test]
fn an_empty_history_round_trips() {
    let text = render_lock(&Default::default()).unwrap();

    assert_eq!(parse_lock(&text).unwrap(), Default::default());
}

#[test]
fn a_conflicted_file_is_saved_as_such_and_reads_back() {
    let mut history = applied_history();
    history.files[1].conflicted = true;

    let text = render_lock(&history).unwrap();

    assert!(text.ends_with("base = true\nconflicted = true\n"), "{text}");
    assert_eq!(parse_lock(&text).unwrap(), history);
}

#[test]
fn a_lock_of_format_version_1_is_still_read() {
    let text = EXPECTED_LOCK.replace("version = 2", "version = 1");

    let history = parse_lock(&text).unwrap();

    assert_eq!(history.files.len(), 2);
    assert!(history.files.iter().all(|file| !file.conflicted));
}

#[test]
fn a_version_1_lock_that_records_a_conflict_is_refused() {
    let mut history = applied_history();
    history.files[1].conflicted = true;
    let text = render_lock(&history)
        .unwrap()
        .replace("version = 2", "version = 1");

    let error = parse_lock(&text).unwrap_err();

    assert!(matches!(&error, HistoryError::Unreadable(m) if m.contains("version 2")));
}
