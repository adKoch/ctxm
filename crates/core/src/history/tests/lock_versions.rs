//! Older lock formats still read, and a key is read only from the version that added it
//! (ADR-004): `conflicted` from 2, `base_executable` from 3 (TSK-040).

use super::applied_history;
use crate::history::{parse_lock, render_lock, HistoryError};

/// A lock as format version 2 wrote it: no original flag.
const VERSION_2_LOCK: &str = r#"version = 2

[[templates]]
name = "go"
source = "local"
commit = "c0ffee1"

[[files]]
path = "CLAUDE.md"
template = "go"
merge_type = "markdown-merge"
executable = true
base = true
"#;

#[test]
fn a_lock_of_format_version_2_is_read_with_the_original_flag_unknown() {
    let history = parse_lock(VERSION_2_LOCK).unwrap();

    let file = history.file("CLAUDE.md").unwrap();
    assert!(file.has_base);
    assert_eq!(file.base_executable, None);
}

#[test]
fn a_lock_of_format_version_1_is_still_read() {
    let text = VERSION_2_LOCK.replace("version = 2", "version = 1");

    let history = parse_lock(&text).unwrap();

    let file = history.file("CLAUDE.md").unwrap();
    assert!(!file.conflicted);
    assert_eq!(file.base_executable, None);
}

#[test]
fn a_version_1_lock_that_records_a_conflict_is_refused() {
    let text = VERSION_2_LOCK.replace("version = 2", "version = 1") + "conflicted = true\n";

    let error = parse_lock(&text).unwrap_err();

    assert!(matches!(
        &error,
        HistoryError::NeedsVersion { version: 2, .. }
    ));
}

#[test]
fn an_older_lock_that_records_an_original_flag_is_refused() {
    for version in ["version = 1", "version = 2"] {
        let text = VERSION_2_LOCK.replace("version = 2", version) + "base_executable = true\n";

        let error = parse_lock(&text).unwrap_err();

        assert!(matches!(
            &error,
            HistoryError::NeedsVersion { version: 3, .. }
        ));
    }
}

#[test]
fn a_recorded_executable_original_reads_back() {
    let mut history = applied_history();
    history.files[1].base_executable = Some(true);

    let text = render_lock(&history).unwrap();

    assert!(
        text.ends_with("base = true\nbase_executable = true\n"),
        "{text}"
    );
    assert_eq!(parse_lock(&text).unwrap(), history);
}

#[test]
fn an_original_flag_without_a_base_is_refused_on_save_and_read() {
    let mut history = applied_history();
    history.files[0].base_executable = Some(false);
    let text = render_lock(&applied_history())
        .unwrap()
        .replace("base = false\n", "base = false\nbase_executable = false\n");

    let saved = render_lock(&history).unwrap_err();
    let read = parse_lock(&text).unwrap_err();

    assert!(
        matches!(saved, HistoryError::Inconsistent { .. }),
        "{saved:?}"
    );
    assert_eq!(read, saved);
}
