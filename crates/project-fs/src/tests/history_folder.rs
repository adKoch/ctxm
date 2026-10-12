//! Removals clean the folders they empty inside `.ctxm/`, `.ctxm` itself included, and never a
//! folder of the project (TSK-034, TSK-044; REQ-001 §6).

use ctxm_core::history::{FileChange, ProjectFiles};

use super::project::{plan, write, TestProject};

/// A history of one managed file with a base: the lock and both copies.
fn project_with_history() -> TestProject {
    let project = TestProject::new();
    project.put(".ctxm/ctxm.lock", "lock");
    project.put(".ctxm/base/docs/a.md", "base");
    project.put(".ctxm/rendered/docs/a.md", "rendered");
    project.put("docs/a.md", "rendered");
    project
}

fn remove_the_whole_history() -> Vec<FileChange> {
    vec![
        FileChange::remove(".ctxm/ctxm.lock"),
        FileChange::remove(".ctxm/base/docs/a.md"),
        FileChange::remove(".ctxm/rendered/docs/a.md"),
    ]
}

#[test]
fn removing_cleans_emptied_folders_in_the_history_only() {
    let project = TestProject::new();
    project.put(".ctxm/base/docs/a.md", "a");
    project.put(".ctxm/ctxm.lock", "lock");
    project.put("docs/b.md", "b");

    let changes = vec![
        FileChange::remove(".ctxm/base/docs/a.md"),
        FileChange::remove("docs/b.md"),
        FileChange::remove("never/existed.md"),
    ];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("removed");

    assert!(!project.exists(".ctxm/base"));
    assert!(project.exists(".ctxm/ctxm.lock"));
    assert!(project.exists("docs"));
    assert!(!project.exists("docs/b.md"));
}

#[test]
fn removing_a_history_path_that_is_a_file_keeps_the_project_folder() {
    let project = TestProject::new();
    project.put(".ctxm", "not a folder");

    let changes = vec![FileChange::remove(".ctxm")];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("removed");

    assert!(project.path("").exists());
    assert!(!project.exists(".ctxm"));
}

#[test]
fn a_plan_that_empties_the_history_leaves_no_history_folder() {
    let project = project_with_history();
    let mut changes = remove_the_whole_history();
    changes.push(write("docs/a.md", "original"));

    project
        .adapter()
        .write_all(&plan(changes))
        .expect("written");

    assert!(!project.exists(".ctxm"));
    assert_eq!(project.text("docs/a.md"), "original");
}

#[test]
fn a_history_file_the_plan_did_not_remove_keeps_the_history_folder() {
    let project = project_with_history();
    project.put(".ctxm/notes.txt", "the user's");

    project
        .adapter()
        .write_all(&plan(remove_the_whole_history()))
        .expect("removed");

    assert_eq!(project.text(".ctxm/notes.txt"), "the user's");
    assert!(!project.exists(".ctxm/base"));
    assert!(!project.exists(".ctxm/rendered"));
}

#[test]
fn an_empty_folder_the_plan_did_not_empty_keeps_the_history_folder() {
    let project = project_with_history();
    std::fs::create_dir(project.path(".ctxm/mine")).expect("folder");

    project
        .adapter()
        .write_all(&plan(remove_the_whole_history()))
        .expect("removed");

    assert!(project.exists(".ctxm/mine"));
}

#[test]
fn a_failing_plan_that_empties_the_history_keeps_the_history_folder() {
    let project = project_with_history();
    project.put("locked/l.md", "l");
    project.set_mode("locked", 0o555);
    let before = project.snapshot();
    let mut changes = remove_the_whole_history();
    changes.push(write("locked/new.md", "L"));

    project.adapter().write_all(&plan(changes)).unwrap_err();

    assert_eq!(project.snapshot(), before);
    project.set_mode("locked", 0o755);
}
