//! Saving an apply through the port: stored copies, the lock, and all-or-nothing.

use super::applied_history;
use super::memory_files::MemoryProject;
use crate::history::{
    compose_save, load_history, read_base, read_rendered, AppliedFile, BaseCopy, HistoryError,
    ProjectError, ProjectFiles,
};

fn applied_files() -> Vec<AppliedFile> {
    vec![
        AppliedFile {
            path: "CLAUDE.md".to_string(),
            merged: b"# Mine\n# Go\n".to_vec(),
            base: BaseCopy::Store(b"# Mine\n".to_vec()),
            rendered: b"# Mine\n# Go\n".to_vec(),
        },
        AppliedFile {
            path: ".claude/settings.json".to_string(),
            merged: b"{}\n".to_vec(),
            base: BaseCopy::None,
            rendered: b"{}\n".to_vec(),
        },
    ]
}

fn project_before_the_apply() -> MemoryProject {
    MemoryProject::default().with_file("CLAUDE.md", "# Mine\n")
}

#[test]
fn the_history_is_saved_and_read_back_through_the_port() {
    let mut project = project_before_the_apply();
    let plan = compose_save(&applied_history(), &applied_files()).unwrap();

    project.write_all(&plan).unwrap();

    assert_eq!(load_history(&project).unwrap(), Some(applied_history()));
}

#[test]
fn base_is_kept_only_for_a_file_that_existed_and_rendered_for_both() {
    let mut project = project_before_the_apply();
    let plan = compose_save(&applied_history(), &applied_files()).unwrap();

    project.write_all(&plan).unwrap();

    let history = applied_history();
    let (settings, claude) = (&history.files[0], &history.files[1]);
    let base = |file| read_base(&project, file).unwrap();
    let rendered = |file| read_rendered(&project, file).unwrap();
    assert_eq!(base(claude), Some(b"# Mine\n".to_vec()));
    assert_eq!(base(settings), None);
    assert_eq!(rendered(claude), b"# Mine\n# Go\n".to_vec());
    assert_eq!(rendered(settings), b"{}\n".to_vec());
}

#[test]
fn the_managed_files_are_written_with_the_executable_flag_of_the_history() {
    let mut history = applied_history();
    history.files[0].executable = true;
    let mut project = project_before_the_apply();

    project
        .write_all(&compose_save(&history, &applied_files()).unwrap())
        .unwrap();

    assert!(project.is_executable(".claude/settings.json"));
    assert!(!project.is_executable("CLAUDE.md"));
    assert!(!project.is_executable(".ctxm/rendered/.claude/settings.json"));
}

#[test]
fn a_project_without_a_lock_has_no_history() {
    assert_eq!(load_history(&project_before_the_apply()).unwrap(), None);
}

#[test]
fn a_failed_write_leaves_the_project_as_it_was() {
    let mut project = project_before_the_apply().with_read_only(".ctxm/rendered/CLAUDE.md");
    let plan = compose_save(&applied_history(), &applied_files()).unwrap();

    let error = project.write_all(&plan).unwrap_err();

    assert!(matches!(error, ProjectError::Failed { .. }));
    assert_eq!(project.paths(), vec!["CLAUDE.md"]);
    assert_eq!(project.text("CLAUDE.md").unwrap(), "# Mine\n");
}

#[test]
fn a_folder_where_a_file_goes_fails_the_whole_plan() {
    let mut project = MemoryProject::default().with_file("CLAUDE.md/inner", "x");
    let plan = compose_save(&applied_history(), &applied_files()).unwrap();

    let error = project.write_all(&plan).unwrap_err();

    assert_eq!(error, ProjectError::NotAFile("CLAUDE.md".to_string()));
    assert_eq!(project.paths(), vec!["CLAUDE.md/inner"]);
}

#[test]
fn an_applied_file_the_history_does_not_list_is_refused() {
    let mut applied = applied_files();
    applied[0].path = "OTHER.md".to_string();

    let error = compose_save(&applied_history(), &applied).unwrap_err();

    assert!(matches!(error, HistoryError::Inconsistent { .. }));
}

#[test]
fn a_base_copy_that_disagrees_with_the_history_is_refused() {
    let mut applied = applied_files();
    applied[1].base = BaseCopy::Store(b"was here".to_vec());

    let error = compose_save(&applied_history(), &applied).unwrap_err();

    assert!(matches!(error, HistoryError::Inconsistent { .. }));
}
