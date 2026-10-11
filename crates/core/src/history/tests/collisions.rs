//! Paths that name one file on a case-folding file system, or a file that is also a folder.

use super::applied_history;
use super::memory_files::MemoryProject;
use crate::history::{
    render_lock, FileChange, HistoryError, ProjectError, ProjectFiles, WritePlan,
};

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

#[test]
fn a_symlink_inside_the_history_folder_refuses_the_write() {
    let mut project = MemoryProject::default().with_symlink(".ctxm");
    let plan = WritePlan::new(vec![FileChange::remove(".ctxm/ctxm.lock")]).unwrap();

    let error = project.write_all(&plan).unwrap_err();

    assert!(matches!(error, ProjectError::ThroughSymlink(_)));
}

#[test]
fn a_symlink_that_stays_inside_the_project_refuses_the_read() {
    let project = MemoryProject::default().with_symlink("docs");

    let error = project.read("docs/.ctxm/base/x").unwrap_err();

    assert_eq!(
        error,
        ProjectError::ThroughSymlink("docs/.ctxm/base/x".to_string())
    );
}
