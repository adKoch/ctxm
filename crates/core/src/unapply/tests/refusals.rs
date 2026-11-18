//! What an unapply refuses: a conflicted file, something not applied or managed, a broken
//! history.

use super::unapplying;
use super::{applied, delete, plan_with_error};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, render_lock, HistoryError, ProjectFiles};
use crate::unapply::{UnapplyError, UnapplyRequest};

/// `applied` with CLAUDE.md recorded conflicted, as an update leaves it.
fn conflicted() -> MemoryProject {
    let mut project = applied();
    let mut history = load_history(&project).unwrap().unwrap();
    let claude = history
        .files
        .iter_mut()
        .find(|file| file.path == "CLAUDE.md");
    claude.unwrap().conflicted = true;
    let lock = render_lock(&history).unwrap();
    super::write(&mut project, ".ctxm/ctxm.lock", lock.as_bytes(), false);
    project
}

#[test]
fn a_conflicted_file_is_refused_pointing_to_resolve() {
    let error = plan_with_error(&conflicted(), UnapplyRequest::Template("go"));

    assert_eq!(error, UnapplyError::Conflicted("CLAUDE.md".to_string()));
    assert!(
        error.to_string().contains("ctxm resolve CLAUDE.md"),
        "{error}"
    );
}

#[test]
fn a_conflicted_file_is_refused_when_named_alone() {
    let error = plan_with_error(&conflicted(), UnapplyRequest::File("CLAUDE.md"));

    assert_eq!(error, UnapplyError::Conflicted("CLAUDE.md".to_string()));
}

#[test]
fn a_conflicted_file_is_refused_when_its_original_is_asked_for() {
    let error = plan_with_error(&conflicted(), UnapplyRequest::TakeOriginal("CLAUDE.md"));

    assert_eq!(error, UnapplyError::Conflicted("CLAUDE.md".to_string()));
}

#[test]
fn another_file_of_a_project_with_a_conflict_can_be_unapplied() {
    let project = conflicted();

    let plan = unapplying(&project, UnapplyRequest::File("docs/notes.md"));

    assert!(plan.is_ok());
}

#[test]
fn a_template_not_applied_and_a_file_not_managed_are_refused() {
    let none = MemoryProject::default();
    let error = plan_with_error(&none, UnapplyRequest::Template("go"));
    assert_eq!(error, UnapplyError::NotApplied("go".to_string()));

    let error = plan_with_error(&applied(), UnapplyRequest::Template("rust"));
    assert_eq!(error, UnapplyError::NotApplied("rust".to_string()));

    let error = plan_with_error(&applied(), UnapplyRequest::File("README.md"));
    assert_eq!(error, UnapplyError::NotManaged("README.md".to_string()));
}

#[test]
fn a_missing_base_copy_is_refused_never_taken_for_a_created_file() {
    let mut project = applied();
    delete(&mut project, ".ctxm/base/CLAUDE.md");

    let error = plan_with_error(&project, UnapplyRequest::Template("go"));

    assert!(matches!(
        error,
        UnapplyError::History(HistoryError::MissingCopy { copy: "base", .. })
    ));
    assert!(project.read("CLAUDE.md").unwrap().is_some());
}
