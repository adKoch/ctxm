//! Scenarios of TSK-030: each managed file's state, and a broken history as an error.

use super::{compare, project_status, Current, FileState};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{
    compose_save, render_lock, AppliedFile, AppliedTemplate, BaseCopy, FileChange, History,
    HistoryError, ManagedFile, ProjectError, ProjectFiles, TemplatePin, WritePlan,
};
use crate::MergeType;

fn managed(path: &str) -> ManagedFile {
    ManagedFile {
        path: path.to_string(),
        templates: vec!["rust".to_string()],
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
        base_executable: None,
        conflicted: false,
    }
}

fn history() -> History {
    History {
        templates: vec![AppliedTemplate {
            name: "rust".to_string(),
            source: "local".to_string(),
            pin: TemplatePin::Commit("c0ffee1".to_string()),
        }],
        values: Default::default(),
        defaults: Default::default(),
        files: vec![managed("a.md"), managed("b.md"), managed("c.md")],
        folders: Vec::new(),
    }
}

/// A project where ctxm wrote `a.md`, `b.md` and `c.md`, each holding "one\ntwo\n".
fn applied_project() -> MemoryProject {
    let applied: Vec<AppliedFile> = ["a.md", "b.md", "c.md"]
        .iter()
        .map(|path| AppliedFile {
            path: path.to_string(),
            merged: b"one\ntwo\n".to_vec(),
            base: BaseCopy::None,
            rendered: b"one\ntwo\n".to_vec(),
        })
        .collect();
    let mut project = MemoryProject::default();
    project
        .write_all(&compose_save(&history(), &applied).unwrap())
        .unwrap();
    project
}

fn without(mut project: MemoryProject, path: &str) -> MemoryProject {
    let plan = WritePlan::new(vec![FileChange::remove(path)]).unwrap();
    project.write_all(&plan).unwrap();
    project
}

fn states(project: &MemoryProject) -> Vec<(String, FileState)> {
    let status = project_status(project).unwrap().unwrap();
    status
        .files
        .into_iter()
        .map(|file| (file.file.path, file.state))
        .collect()
}

#[test]
fn each_file_is_unchanged_modified_or_missing() {
    let project = without(applied_project().with_file("b.md", "one\nTWO\n"), "c.md");

    assert_eq!(
        states(&project),
        [
            ("a.md".to_string(), FileState::Unchanged),
            ("b.md".to_string(), FileState::Modified),
            ("c.md".to_string(), FileState::Missing),
        ]
    );
}

#[test]
fn the_status_names_the_applied_templates() {
    let status = project_status(&applied_project()).unwrap().unwrap();

    assert_eq!(status.templates, history().templates);
}

#[test]
fn a_project_without_a_lock_is_not_managed() {
    let project = MemoryProject::default().with_file("CLAUDE.md", "mine");

    assert_eq!(project_status(&project).unwrap(), None);
}

#[test]
fn a_missing_rendered_copy_is_an_error_not_a_state() {
    let project = without(applied_project(), ".ctxm/rendered/b.md");

    let error = project_status(&project).unwrap_err();

    let expected = HistoryError::MissingCopy {
        copy: "rendered",
        path: "b.md".to_string(),
    };
    assert_eq!(error, expected);
}

#[test]
fn a_lock_that_cannot_be_parsed_is_an_error() {
    let project = applied_project().with_file(".ctxm/ctxm.lock", "version = 1\n[[nonsense");

    let error = project_status(&project).unwrap_err();

    assert!(matches!(error, HistoryError::Unreadable(_)), "{error:?}");
}

#[test]
fn a_file_the_lock_records_as_conflicted_is_conflicted_whatever_is_on_disk() {
    let mut conflicted = history();
    conflicted.files[1].conflicted = true;
    conflicted.files[2].conflicted = true;
    let lock = render_lock(&conflicted).unwrap();
    let project = without(applied_project(), "c.md").with_file(".ctxm/ctxm.lock", &lock);

    let status = project_status(&project).unwrap().unwrap();

    let states: Vec<FileState> = status.files.iter().map(|file| file.state.clone()).collect();
    let expected = [
        FileState::Unchanged,
        FileState::Conflicted,
        FileState::Conflicted,
    ];
    assert_eq!(states, expected);
    assert_eq!(status.conflicted_files(), 2);
}

#[test]
fn a_managed_file_that_is_a_symlink_is_unreadable_and_not_read_through() {
    let project = applied_project().with_symlink("a.md");

    let comparison = compare(&project, &managed("a.md")).unwrap();

    let refused = ProjectError::ThroughSymlink("a.md".to_string());
    assert_eq!(comparison.current, Current::Unreadable(refused.clone()));
    assert_eq!(comparison.state(), FileState::Unreadable(refused));
}
