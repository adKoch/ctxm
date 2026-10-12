//! The folders an apply created go once empty, after every change succeeded, and never through a
//! symlink; `is_folder` tells the apply which folders exist (DEF-002).

use std::cell::Cell;
use std::fs;
use std::io;
use std::path::Path;

use ctxm_core::history::{FileChange, ProjectError, ProjectFiles, WritePlan};

use super::project::{plan, write, TestProject};

fn removing(changes: Vec<FileChange>, folders: &[&str]) -> WritePlan {
    let folders = folders.iter().map(|folder| folder.to_string()).collect();
    plan(changes).removing_empty_folders(folders).expect("plan")
}

#[test]
fn the_named_folders_go_once_their_files_are_removed_deepest_first() {
    let project = TestProject::new();
    project.put(".claude/hooks/a.sh", "a");

    let changes = vec![FileChange::remove(".claude/hooks/a.sh")];
    let plan = removing(changes, &[".claude", ".claude/hooks"]);
    project.adapter().write_all(&plan).expect("written");

    assert!(!project.exists(".claude"));
}

#[test]
fn a_named_folder_with_content_stays() {
    let project = TestProject::new();
    project.put(".claude/hooks/a.sh", "a");
    project.put(".claude/mine.md", "mine");

    let changes = vec![FileChange::remove(".claude/hooks/a.sh")];
    let plan = removing(changes, &[".claude", ".claude/hooks"]);
    project.adapter().write_all(&plan).expect("written");

    assert!(!project.exists(".claude/hooks"));
    assert_eq!(project.text(".claude/mine.md"), "mine");
}

#[test]
fn a_failed_plan_removes_no_folder() {
    let project = TestProject::new();
    project.put(".claude/a.sh", "a");
    project.put("b.md", "b");
    let changes = vec![FileChange::remove(".claude/a.sh"), write("b.md", "new")];
    let plan = removing(changes, &[".claude"]);
    let mut adapter = project.adapter().with_rename(first_rename_failing());
    adapter.write_all(&plan).unwrap_err();

    assert_eq!(project.text(".claude/a.sh"), "a");
    assert_eq!(project.text("b.md"), "b");
}

/// The write's rename into place fails; the rollback's renames work.
fn first_rename_failing() -> crate::undo::Rename {
    let calls = Cell::new(0);
    Box::new(move |from: &Path, to: &Path| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            return Err(io::Error::other("injected rename failure"));
        }
        fs::rename(from, to)
    })
}

#[test]
fn a_folder_behind_a_symlink_is_never_removed() {
    let project = TestProject::new();
    let outside = project.outside.path().join("empty");
    fs::create_dir(&outside).expect("outside folder");
    project.link("linked", project.outside.path());

    let plan = removing(Vec::new(), &["linked/empty"]);
    project.adapter().write_all(&plan).expect("written");

    assert!(outside.exists());
}

#[test]
fn is_folder_tells_a_folder_from_nothing_and_refuses_a_file_or_a_link() {
    let project = TestProject::new();
    project.put("docs/a.md", "a");
    project.link("linked", project.outside.path());
    let adapter = project.adapter();

    assert!(adapter.is_folder("docs").expect("folder"));
    assert!(!adapter.is_folder("missing/deeper").expect("nothing"));
    let file = adapter.is_folder("docs/a.md").unwrap_err();
    assert_eq!(file, ProjectError::NotAFile("docs/a.md".to_string()));
    let link = adapter.is_folder("linked").unwrap_err();
    assert_eq!(link, ProjectError::ThroughSymlink("linked".to_string()));
}
