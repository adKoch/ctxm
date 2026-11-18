//! TSK-036: taking a file's original back as it was, discarding the user's edits to it.

use super::flag::applied_plain;
use super::unapplying;
use super::{applied, delete, edit, library, plan_with_error, write, CLAUDE_MD};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::unapply::{UnapplyChange, UnapplyError, UnapplyPlan, UnapplyRequest};

fn take(project: &MemoryProject, path: &str) -> UnapplyPlan {
    unapplying(project, UnapplyRequest::TakeOriginal(path)).unwrap()
}

fn managed_paths(project: &MemoryProject) -> Vec<String> {
    let history = load_history(project).unwrap().unwrap();
    history.files.into_iter().map(|file| file.path).collect()
}

#[test]
fn an_edited_file_gets_its_original_back_byte_for_byte() {
    let mut project = applied();
    edit(&mut project, "CLAUDE.md", |text| format!("{text}Mine.\n"));

    let plan = take(&project, "CLAUDE.md");
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(plan.files().len(), 1);
    assert_eq!(plan.files()[0].change, UnapplyChange::Restore);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(project.is_executable("CLAUDE.md"));
    assert_eq!(
        managed_paths(&project),
        [".claude/settings.json", "docs/notes.md"]
    );
}

#[test]
fn a_flag_the_user_changed_is_set_back_to_the_recorded_one() {
    let mut project = applied_plain(&library());
    let applied = project.text("CLAUDE.md").unwrap();
    write(&mut project, "CLAUDE.md", applied.as_bytes(), true);

    let plan = take(&project, "CLAUDE.md");
    project.write_all(plan.write_plan()).unwrap();

    assert!(!plan.files()[0].executable);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(!project.is_executable("CLAUDE.md"));
}

#[test]
fn a_file_the_user_deleted_comes_back() {
    let mut project = applied();
    delete(&mut project, "CLAUDE.md");

    let plan = take(&project, "CLAUDE.md");
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(plan.files()[0].change, UnapplyChange::Restore);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
}

#[test]
fn a_file_already_back_as_its_original_is_unchanged_and_released() {
    let mut project = applied();
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), true);

    let plan = take(&project, "CLAUDE.md");
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(plan.files()[0].change, UnapplyChange::Unchanged);
    assert!(!managed_paths(&project).contains(&"CLAUDE.md".to_string()));
}

#[test]
fn a_file_the_apply_created_has_no_original_to_take() {
    let project = applied();

    let error = plan_with_error(
        &project,
        UnapplyRequest::TakeOriginal(".claude/settings.json"),
    );

    let path = ".claude/settings.json".to_string();
    assert_eq!(error, UnapplyError::NoOriginal(path));
    assert!(error.to_string().contains("ctxm created it"), "{error}");
}

#[test]
fn a_file_not_managed_is_refused() {
    let error = plan_with_error(&applied(), UnapplyRequest::TakeOriginal("README.md"));

    assert_eq!(error, UnapplyError::NotManaged("README.md".to_string()));
}

#[test]
fn its_identifier_differs_from_unapplying_the_file() {
    let project = applied();

    let unapplied = unapplying(&project, UnapplyRequest::File("CLAUDE.md")).unwrap();

    assert_ne!(take(&project, "CLAUDE.md").id(), unapplied.id());
}
