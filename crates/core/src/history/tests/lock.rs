//! The lock format: what it holds, that it reads back, and that it is readable by hand.

use super::applied_history;
use crate::history::{parse_lock, render_lock, HistoryError};

#[test]
fn a_saved_lock_reads_back_as_the_same_history() {
    let history = applied_history();

    let text = render_lock(&history).unwrap();

    assert_eq!(parse_lock(&text).unwrap(), history);
}

pub(super) const EXPECTED_LOCK: &str = concat!(
    "version = 9\n",
    "ctxm_version = \"",
    env!("CARGO_PKG_VERSION"),
    "\"\n",
    r#"folders = [".claude"]

[values]
lang = "go"

[[templates]]
name = "go"
source = "local"
commit = "c0ffee1"

[[files]]
path = ".claude/settings.json"
templates = ["go"]
merge_type = "toml-merge"
executable = true
base = false

[[files]]
path = "CLAUDE.md"
templates = ["go"]
merge_type = "markdown-merge"
executable = false
base = true
base_executable = false
"#
);

#[test]
fn the_lock_holds_template_pin_values_and_files_with_merge_type_and_executable_flag() {
    let mut history = applied_history();
    history.files[0].executable = true;

    let text = render_lock(&history).unwrap();

    assert_eq!(text, EXPECTED_LOCK);
}

#[test]
fn a_newer_lock_that_adds_keys_is_reported_as_a_newer_version() {
    let text = "version = 10\nnewthing = true\n";

    assert_eq!(
        parse_lock(text).unwrap_err(),
        HistoryError::UnsupportedVersion(10)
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
fn files_are_saved_in_sorted_order() {
    let mut history = applied_history();
    history.files.reverse();

    let text = render_lock(&history).unwrap();

    assert_eq!(parse_lock(&text).unwrap(), applied_history());
}

#[test]
fn a_lock_of_a_newer_format_version_is_refused() {
    let text = render_lock(&applied_history()).unwrap();

    let error = parse_lock(&text.replace("version = 9", "version = 10")).unwrap_err();

    assert_eq!(error, HistoryError::UnsupportedVersion(10));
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

    assert!(
        text.ends_with("base = true\nbase_executable = false\nconflicted = true\n"),
        "{text}"
    );
    assert_eq!(parse_lock(&text).unwrap(), history);
}
