//! The folders an apply created (DEF-002): what the lock may say of them, how an older lock
//! reads, which folders are missing before a write and which an unapply frees.

use super::{applied_history, file};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{freed_folders, missing_folders, parse_lock, render_lock, HistoryError};
use crate::MergeType;

fn refused_folder(folder: &str) -> HistoryError {
    let mut history = applied_history();
    history.folders.push(folder.to_string());
    render_lock(&history).unwrap_err()
}

#[test]
fn a_folder_inside_ctxm_a_duplicate_or_a_managed_file_is_refused() {
    let inside = refused_folder(".ctxm/base");
    let twice = refused_folder(".claude");
    let file = refused_folder("CLAUDE.md");

    assert!(matches!(inside, HistoryError::InsideHistoryFolder(_)));
    assert!(matches!(
        twice,
        HistoryError::Duplicate { kind: "folder", .. }
    ));
    assert!(matches!(file, HistoryError::Inconsistent { .. }));
    assert!(matches!(
        refused_folder("../up"),
        HistoryError::UnsafePath { .. }
    ));
}

#[test]
fn a_version_3_lock_reads_without_folders_and_may_not_name_any() {
    let text = render_lock(&applied_history()).unwrap();
    let old = text.replace("version = 4", "version = 3");

    let without = old.replace("folders = [\".claude\"]\n", "");

    assert!(parse_lock(&without).unwrap().folders.is_empty());
    assert!(
        matches!(parse_lock(&old), Err(HistoryError::Unreadable(m)) if m.contains("version 4"))
    );
}

#[test]
fn only_the_folders_missing_now_are_recorded_outermost_included() {
    let project = MemoryProject::default()
        .with_folder("a")
        .with_file("b/user.md", "x");
    let created = ["a/x/y/1.md", "a/x/2.md", "b/c/3.md", "top.md"];

    let missing = missing_folders(&project, created).unwrap();

    assert_eq!(missing, ["a/x", "a/x/y", "b/c"]);
}

#[test]
fn an_unapply_frees_only_the_folders_no_managed_file_is_left_in() {
    let before = applied_history();
    let mut after = applied_history();
    after.files.retain(|managed| managed.path == "CLAUDE.md");
    after
        .files
        .push(file("kept/a.md", MergeType::Replace, false));
    let mut before_with_kept = before.clone();
    before_with_kept.folders.push("kept".to_string());

    let freed = freed_folders(&before_with_kept, Some(&mut after));

    assert_eq!(freed, [".claude"]);
    assert_eq!(after.folders, ["kept"]);
    assert_eq!(freed_folders(&before, None), [".claude"]);
}
