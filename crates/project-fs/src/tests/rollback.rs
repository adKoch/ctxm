//! A step that fails after others succeeded takes every earlier step back.

use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

use ctxm_core::history::{FileChange, ProjectError, ProjectFiles};

use super::project::{plan, write, TestProject};
use crate::undo::Rename;

/// A rename that fails from its `first_failure`-th call on (1 is the first call).
fn failing_from(first_failure: usize) -> Rename {
    failing_between(first_failure, usize::MAX)
}

/// A rename that fails only at its `call`-th call, so that the rollback's renames work.
fn failing_at(call: usize) -> Rename {
    failing_between(call, call)
}

fn failing_between(first: usize, last: usize) -> Rename {
    let calls = Cell::new(0);
    Box::new(move |from: &Path, to: &Path| {
        calls.set(calls.get() + 1);
        if (first..=last).contains(&calls.get()) {
            return Err(io::Error::other("injected rename failure"));
        }
        fs::rename(from, to)
    })
}

fn project_with_two_files() -> TestProject {
    let project = TestProject::new();
    project.put("a.md", "a");
    project.put("sub/b.md", "b");
    project
}

fn replace_both_and_create_in_new_folder() -> Vec<FileChange> {
    vec![
        write("a.md", "A"),
        write("new/deep/c.md", "C"),
        write("sub/b.md", "B"),
    ]
}

#[test]
fn a_failing_second_rename_restores_the_first_file_and_removes_the_new_folders() {
    let project = project_with_two_files();
    let before = project.snapshot();
    let mut adapter = project.adapter().with_rename(failing_at(2));

    let error = adapter
        .write_all(&plan(replace_both_and_create_in_new_folder()))
        .unwrap_err();

    assert!(matches!(error, ProjectError::Failed { ref path, .. } if path == "new/deep/c.md"));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_failing_last_rename_leaves_no_temporary_or_backup_file() {
    let project = project_with_two_files();
    let before = project.snapshot();
    let mut adapter = project.adapter().with_rename(failing_at(3));

    let error = adapter
        .write_all(&plan(replace_both_and_create_in_new_folder()))
        .unwrap_err();

    assert!(matches!(error, ProjectError::Failed { ref path, .. } if path == "sub/b.md"));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_read_only_folder_fails_the_second_change_after_the_first_was_written() {
    let project = project_with_two_files();
    project.set_mode("sub", 0o555);
    let before = project.snapshot();

    let changes = vec![write("a.md", "A"), write("sub/new.md", "N")];
    let result = project.adapter().write_all(&plan(changes));
    project.set_mode("sub", 0o755);

    assert!(matches!(result, Err(ProjectError::Failed { ref path, .. }) if path == "sub/new.md"));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_rollback_that_fails_names_the_file_left_changed() {
    let project = project_with_two_files();
    let mut adapter = project.adapter().with_rename(failing_from(2));

    let changes = vec![write("a.md", "A"), write("sub/b.md", "B")];
    let error = adapter.write_all(&plan(changes)).unwrap_err();

    assert!(matches!(error, ProjectError::RollbackFailed { ref path, .. } if path == "a.md"));
    assert_eq!(project.text("a.md"), "A");
    assert_eq!(project.text("sub/b.md"), "b");
    assert!(!project
        .snapshot()
        .keys()
        .any(|name| name.starts_with("sub/.")));
}

#[test]
fn a_stray_file_at_the_backup_name_is_never_replaced() {
    let project = project_with_two_files();
    let stray = format!(".a.md.ctxm-bak-{}-2", std::process::id());
    project.put(&stray, "stray");
    let before = project.snapshot();

    let error = project.adapter().write_all(&plan(vec![write("a.md", "A")]));

    assert!(matches!(error, Err(ProjectError::Failed { ref path, .. }) if path == "a.md"));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_failed_removal_restores_the_removed_file() {
    let project = project_with_two_files();
    let before = project.snapshot();
    let changes = vec![FileChange::remove("a.md"), write("sub/b.md", "B")];
    let mut adapter = project.adapter().with_rename(failing_at(1));

    let error = adapter.write_all(&plan(changes)).unwrap_err();

    assert!(matches!(error, ProjectError::Failed { .. }));
    assert_eq!(project.snapshot(), before);
}
