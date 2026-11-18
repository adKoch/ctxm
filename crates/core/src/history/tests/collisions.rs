//! Paths that name one file on a case-folding file system, or a file that is also a folder.

use std::time::{Duration, Instant};

use super::applied_history;
use crate::history::{render_lock, FileChange, HistoryError, ProjectError, WritePlan};
use crate::history::{History, ManagedFile};
use crate::MergeType;

#[test]
fn a_lock_with_two_spellings_of_one_file_is_refused() {
    let mut history = applied_history();
    history.files[1].path = "claude.MD".to_string();
    history.files[0].path = "CLAUDE.md".to_string();

    let error = render_lock(&history).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::Duplicate { kind: "file", .. }
    ));
}

#[test]
fn a_lock_with_a_file_that_is_also_a_folder_is_refused() {
    let mut history = applied_history();
    history.files[0].path = "CLAUDE.md/inner".to_string();

    let error = render_lock(&history).unwrap_err();

    assert_eq!(error, HistoryError::FileIsFolder("CLAUDE.md".to_string()));
}

#[test]
fn a_plan_refuses_two_spellings_of_one_file() {
    let changes = vec![
        FileChange::remove("Docs/A.md"),
        FileChange::remove("docs/a.md"),
    ];

    let error = WritePlan::new(changes).unwrap_err();

    assert_eq!(error, ProjectError::DuplicatePath("docs/a.md".to_string()));
}

#[test]
fn a_plan_refuses_a_file_that_is_a_folder_in_another_letter_case() {
    let changes = vec![FileChange::remove("Docs"), FileChange::remove("docs/a.md")];

    let error = WritePlan::new(changes).unwrap_err();

    assert_eq!(error, ProjectError::Overlap("Docs".to_string()));
}

/// Quadratic checking took half a minute at this size; a hostile lock is untrusted input.
const MANY: usize = 100_000;
const GENEROUS_LIMIT: Duration = Duration::from_secs(5);

#[test]
fn a_lock_with_a_hundred_thousand_files_is_checked_quickly() {
    let history = History {
        files: (0..MANY).map(|n| managed(&format!("d{n}/f"))).collect(),
        ..applied_history()
    };
    let started = Instant::now();

    history.validate().unwrap();

    assert!(started.elapsed() < GENEROUS_LIMIT);
}

#[test]
fn a_plan_with_a_hundred_thousand_files_is_checked_quickly() {
    let changes: Vec<_> = (0..MANY)
        .map(|n| FileChange::remove(&format!("d{n}/f")))
        .collect();
    let started = Instant::now();

    WritePlan::new(changes).unwrap();

    assert!(started.elapsed() < GENEROUS_LIMIT);
}

fn managed(path: &str) -> ManagedFile {
    ManagedFile {
        path: path.to_string(),
        templates: vec!["go".to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        base_executable: None,
        conflicted: false,
    }
}
