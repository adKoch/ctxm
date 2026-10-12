//! DEF-002: a full unapply leaves the project as it was before the apply, folders included. The
//! apply of `go` creates `.claude/` for `.claude/settings.json`; `docs/` was the user's.

use super::{applied, apply, library, plan, write, NOTES_MD};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};

/// The user's project with an empty `folder` of theirs, after `go` was applied.
fn users_project(folder: &str) -> MemoryProject {
    let project = MemoryProject::default().with_file("docs/notes.md", NOTES_MD);
    apply(&library(), project.with_folder(folder))
}

fn unapplied(mut project: MemoryProject) -> MemoryProject {
    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();
    project
}

#[test]
fn the_apply_records_the_folders_it_creates_and_none_of_the_users() {
    let project = applied();

    let history = load_history(&project).unwrap().unwrap();

    assert_eq!(history.folders, [".claude"]);
}

#[test]
fn a_full_unapply_removes_the_folders_the_apply_created() {
    let project = unapplied(applied());

    assert_eq!(project.folders(), ["docs"]);
}

#[test]
fn an_empty_folder_the_user_had_stays() {
    let project = unapplied(users_project(".claude"));

    assert_eq!(project.folders(), [".claude", "docs"]);
}

#[test]
fn a_folder_the_user_filled_after_the_apply_stays_with_their_file() {
    let mut project = applied();
    write(&mut project, ".claude/mine.md", b"mine\n", false);

    let project = unapplied(project);

    assert_eq!(project.folders(), [".claude", "docs"]);
    assert_eq!(project.text(".claude/mine.md").unwrap(), "mine\n");
}

#[test]
fn a_failed_unapply_leaves_every_folder_and_file_as_it_was() {
    let mut project = applied().with_read_only("CLAUDE.md");
    let before = project.folders().join(",");

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap_err();

    assert_eq!(project.folders().join(","), before);
    assert!(project.text(".claude/settings.json").is_some());
}
