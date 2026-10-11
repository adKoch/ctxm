//! The shape of a write plan and the path rule of the port (ADR-008). One construct per case.

use super::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectError, ProjectFiles, WritePlan};
use crate::library::PathProblem;

fn plan_of(path: &str) -> Result<WritePlan, ProjectError> {
    WritePlan::new(vec![FileChange::write(path, b"x".to_vec(), false)])
}

fn unsafe_problem(path: &str) -> PathProblem {
    match plan_of(path).unwrap_err() {
        ProjectError::UnsafePath { problem, .. } => problem,
        other => panic!("expected UnsafePath, got {other:?}"),
    }
}

#[test]
fn a_plan_refuses_a_path_with_dot_dot() {
    assert_eq!(unsafe_problem("a/../../b"), PathProblem::LeavesProject);
}

#[test]
fn a_plan_refuses_an_absolute_path() {
    assert_eq!(unsafe_problem("/etc/hosts"), PathProblem::Absolute);
}

#[test]
fn a_plan_refuses_a_backslash_path() {
    assert_eq!(unsafe_problem("a\\b"), PathProblem::Backslash);
}

#[test]
fn a_plan_refuses_a_path_listed_twice() {
    let changes = vec![FileChange::remove("a"), FileChange::remove("a")];

    assert_eq!(
        WritePlan::new(changes).unwrap_err(),
        ProjectError::DuplicatePath("a".to_string())
    );
}

#[test]
fn a_plan_refuses_a_file_that_is_also_a_folder() {
    let changes = vec![FileChange::remove("a"), FileChange::remove("a/b")];

    assert_eq!(
        WritePlan::new(changes).unwrap_err(),
        ProjectError::Overlap("a".to_string())
    );
}

#[test]
fn the_port_refuses_to_read_a_path_with_dot_dot() {
    let error = MemoryProject::default().read("../secret").unwrap_err();

    assert!(matches!(error, ProjectError::UnsafePath { .. }));
}

#[test]
fn the_port_refuses_a_write_through_a_symlink_that_leaves_the_project() {
    let mut project = MemoryProject::default().with_escaping_link("link");

    let error = project
        .write_all(&plan_of("link/file").unwrap())
        .unwrap_err();

    assert_eq!(error, ProjectError::SymlinkEscape("link/file".to_string()));
    assert!(project.paths().is_empty());
}

#[test]
fn a_refused_path_late_in_a_plan_writes_nothing() {
    let mut project = MemoryProject::default().with_escaping_link("link");
    let changes = vec![
        FileChange::write("fine", b"x".to_vec(), false),
        FileChange::write("link/file", b"x".to_vec(), false),
    ];

    let error = project.write_all(&WritePlan::new(changes).unwrap());

    assert!(error.is_err());
    assert!(project.paths().is_empty());
}

#[test]
fn removing_a_file_removes_it_and_a_missing_file_is_no_error() {
    let mut project = MemoryProject::default().with_file("a", "x");
    let changes = vec![FileChange::remove("a"), FileChange::remove("gone")];

    project
        .write_all(&WritePlan::new(changes).unwrap())
        .unwrap();

    assert!(project.paths().is_empty());
}
