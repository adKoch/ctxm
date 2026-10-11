//! A plan is written all or nothing; unrelated files are left alone.

use ctxm_core::history::{FileChange, ProjectError, ProjectFiles};

use super::project::{plan, write, TestProject};

fn three_files_and_history() -> Vec<FileChange> {
    vec![
        write("CLAUDE.md", "new claude"),
        write(".claude/settings.json", "{}"),
        write(".ctxm/ctxm.lock", "version = 1\n"),
        write(".ctxm/rendered/CLAUDE.md", "new claude"),
    ]
}

#[test]
fn a_plan_creates_and_replaces_files_and_makes_the_folders() {
    let project = TestProject::new();
    project.put("CLAUDE.md", "old claude");

    project
        .adapter()
        .write_all(&plan(three_files_and_history()))
        .expect("written");

    assert_eq!(project.text("CLAUDE.md"), "new claude");
    assert_eq!(project.text(".claude/settings.json"), "{}");
    assert_eq!(project.text(".ctxm/rendered/CLAUDE.md"), "new claude");
}

#[test]
fn a_successful_plan_leaves_no_temporary_or_backup_file() {
    let project = TestProject::new();
    project.put("sub/a.md", "a");
    project.put("sub/gone.md", "g");

    let changes = vec![write("sub/a.md", "A"), FileChange::remove("sub/gone.md")];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("written");

    let names: Vec<String> = project.snapshot().into_keys().collect();
    assert_eq!(names, ["sub", "sub/a.md"]);
}

#[test]
fn a_read_only_file_in_the_plan_refuses_everything_and_changes_nothing() {
    let project = TestProject::new();
    project.put("a.md", "a");
    project.put("c.md", "c");
    project.set_mode("c.md", 0o444);
    let before = project.snapshot();

    let changes = vec![write("a.md", "A"), write("b.md", "B"), write("c.md", "C")];
    let error = project.adapter().write_all(&plan(changes)).unwrap_err();

    assert!(matches!(error, ProjectError::Failed { ref path, .. } if path == "c.md"));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_failed_write_still_says_write() {
    let project = TestProject::new();
    project.put("c.md", "c");
    project.set_mode("c.md", 0o444);

    let error = project.adapter().write_all(&plan(vec![write("c.md", "C")]));

    let message = error.unwrap_err().to_string();
    let expected = "could not write `c.md`, nothing was changed: ";
    assert!(message.starts_with(expected), "{message}");
}

#[test]
fn a_folder_where_a_file_goes_changes_nothing() {
    let project = TestProject::new();
    project.put("a.md", "a");
    project.put("docs/readme.md", "r");
    let before = project.snapshot();

    let changes = vec![write("a.md", "A"), write("b.md", "B"), write("docs", "D")];
    let error = project.adapter().write_all(&plan(changes)).unwrap_err();

    assert_eq!(error, ProjectError::NotAFile("docs".into()));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn a_file_where_a_folder_is_needed_changes_nothing() {
    let project = TestProject::new();
    project.put("docs", "a file");
    let before = project.snapshot();

    let changes = vec![write("a.md", "A"), write("docs/x.md", "X")];
    let error = project.adapter().write_all(&plan(changes)).unwrap_err();

    assert_eq!(error, ProjectError::NotAFile("docs/x.md".into()));
    assert_eq!(project.snapshot(), before);
}

#[test]
fn other_files_untracked_files_and_git_are_untouched() {
    let project = TestProject::new();
    project.put(".git/HEAD", "ref: refs/heads/main");
    project.put("src/main.rs", "fn main() {}");
    project.put("notes.txt", "untracked");
    let before = project.snapshot();

    project
        .adapter()
        .write_all(&plan(vec![write("CLAUDE.md", "x")]))
        .expect("written");

    let mut after = project.snapshot();
    after.remove("CLAUDE.md");
    assert_eq!(after, before);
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
fn removing_the_last_history_file_keeps_the_history_folder() {
    let project = TestProject::new();
    project.put(".ctxm/ctxm.lock", "lock");

    let changes = vec![FileChange::remove(".ctxm/ctxm.lock")];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("removed");

    assert!(project.exists(".ctxm"));
}
