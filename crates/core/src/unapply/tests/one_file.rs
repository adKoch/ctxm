//! One file at a time: only that file is given back and leaves the history; the template leaves
//! with its last file.

use super::{applied, history_paths, CLAUDE_MD};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::unapply::{plan_unapply, UnapplyChange, UnapplyRequest};

fn unapply_file(project: &mut MemoryProject, request: UnapplyRequest) {
    let plan = plan_unapply(project, request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
}

#[test]
fn releasing_the_last_file_one_by_one_takes_the_template_out() {
    let mut project = applied();
    unapply_file(&mut project, UnapplyRequest::File("CLAUDE.md"));
    unapply_file(&mut project, UnapplyRequest::File("docs/notes.md"));
    assert!(load_history(&project).unwrap().is_some());

    let plan = plan_unapply(&project, UnapplyRequest::File(".claude/settings.json")).unwrap();
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(plan.history(), None);
    assert!(history_paths(&project).is_empty());
}

#[test]
fn taking_the_last_files_original_takes_the_template_out() {
    let mut project = applied();
    unapply_file(&mut project, UnapplyRequest::File("docs/notes.md"));
    unapply_file(&mut project, UnapplyRequest::File(".claude/settings.json"));

    let plan = plan_unapply(&project, UnapplyRequest::TakeOriginal("CLAUDE.md")).unwrap();

    assert_eq!(plan.history(), None);
}

#[test]
fn only_the_named_file_is_planned() {
    let project = applied();

    let plan = plan_unapply(&project, UnapplyRequest::File("CLAUDE.md")).unwrap();

    let paths: Vec<_> = plan.files().iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["CLAUDE.md"]);
    assert_eq!(plan.files()[0].change, UnapplyChange::Restore);
}

#[test]
fn the_other_files_stay_managed_as_before() {
    let mut project = applied();
    let before = load_history(&project).unwrap().unwrap();
    let settings = project.text(".ctxm/rendered/.claude/settings.json");
    let plan = plan_unapply(&project, UnapplyRequest::File("CLAUDE.md")).unwrap();

    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    let after = load_history(&project).unwrap().unwrap();
    let mut expected = before.clone();
    expected.files.retain(|file| file.path != "CLAUDE.md");
    assert_eq!(after, expected);
    assert_eq!(
        project.text(".ctxm/rendered/.claude/settings.json"),
        settings
    );
    assert_eq!(project.text(".ctxm/base/CLAUDE.md"), None);
    assert_eq!(project.text(".ctxm/rendered/CLAUDE.md"), None);
}

#[test]
fn the_plan_touches_no_other_managed_file() {
    let project = applied();

    let plan = plan_unapply(&project, UnapplyRequest::File("CLAUDE.md")).unwrap();

    let touched = plan
        .write_plan()
        .changes()
        .iter()
        .map(|change| &change.path);
    let others = ["settings.json", "notes.md"];
    let touches_other = |path: &String| others.iter().any(|other| path.ends_with(other));
    assert!(!touched.clone().any(touches_other), "{touched:?}");
}
