//! Stored copies: keeping a base through an update, and telling a lost copy from "no base".

use super::applied_history;
use super::memory_files::MemoryProject;
use crate::history::{
    compose_save, read_base, read_rendered, AppliedFile, BaseCopy, HistoryError, ProjectFiles,
};

fn claude_update(base: BaseCopy) -> AppliedFile {
    AppliedFile {
        path: "CLAUDE.md".to_string(),
        merged: b"new".to_vec(),
        base,
        rendered: b"new".to_vec(),
    }
}

fn project_with_lock_only() -> MemoryProject {
    let mut project = MemoryProject::default();
    let plan = compose_save(&applied_history(), &[]).unwrap();
    project.write_all(&plan).unwrap();
    project
}

#[test]
fn an_update_can_keep_the_stored_base_without_reading_it() {
    let mut project = MemoryProject::default().with_file(".ctxm/base/CLAUDE.md", "original");
    let applied = [claude_update(BaseCopy::Keep)];

    let plan = compose_save(&applied_history(), &applied).unwrap();
    project.write_all(&plan).unwrap();

    assert_eq!(project.text(".ctxm/base/CLAUDE.md").unwrap(), "original");
    assert_eq!(project.text(".ctxm/rendered/CLAUDE.md").unwrap(), "new");
}

#[test]
fn keeping_a_base_the_history_says_does_not_exist_is_refused() {
    let applied = [AppliedFile {
        path: ".claude/settings.json".to_string(),
        ..claude_update(BaseCopy::Keep)
    }];

    let error = compose_save(&applied_history(), &applied).unwrap_err();

    assert!(matches!(error, HistoryError::Inconsistent { .. }));
}

#[test]
fn a_file_the_apply_created_has_no_base_and_that_is_not_an_error() {
    let project = project_with_lock_only();
    let history = applied_history();

    assert_eq!(read_base(&project, &history.files[0]).unwrap(), None);
}

#[test]
fn a_base_the_lock_promises_but_the_folder_lacks_is_a_missing_copy() {
    let project = project_with_lock_only();
    let history = applied_history();

    let error = read_base(&project, &history.files[1]).unwrap_err();

    assert_eq!(
        error,
        HistoryError::MissingCopy {
            copy: "base",
            path: "CLAUDE.md".to_string()
        }
    );
}

#[test]
fn a_missing_rendered_copy_is_a_missing_copy() {
    let project = project_with_lock_only();
    let history = applied_history();

    let error = read_rendered(&project, &history.files[0]).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::MissingCopy {
            copy: "rendered",
            ..
        }
    ));
}
