//! An unapply plan has the review content, code-running marks and identifier rules of an apply,
//! and planning writes nothing.

use super::unapplying;
use super::{applied, edit, file, plan, write};
use crate::apply::CodeRisk;
use crate::history::tests::memory_files::MemoryProject;
use crate::merge_type::MergeType;
use crate::unapply::UnapplyRequest;

fn snapshot(project: &MemoryProject) -> Vec<(String, Option<String>)> {
    let paths = project.paths().into_iter();
    paths
        .map(|path| (path.to_string(), project.text(path)))
        .collect()
}

#[test]
fn planning_writes_nothing() {
    let project = applied();
    let before = snapshot(&project);

    plan(&project);

    assert_eq!(snapshot(&project), before);
}

#[test]
fn each_file_says_what_it_was_and_what_it_becomes() {
    let project = applied();
    let rendered = project.text("CLAUDE.md");

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.merge_type, MergeType::MarkdownMerge);
    assert_eq!(
        claude.before.clone().map(|b| String::from_utf8(b).unwrap()),
        rendered
    );
    assert_eq!(claude.risks, [CodeRisk::Executable]);
}

#[test]
fn only_restored_files_that_can_run_code_are_counted() {
    let mut project = applied();
    write(&mut project, ".claude/settings.json", b"{}\n", false);
    let plan = plan(&project);
    assert_eq!(plan.code_running_changes(), 1);

    let settings = file(&plan, ".claude/settings.json");
    assert_eq!(settings.risks, [CodeRisk::ClaudeSettings]);
}

#[test]
fn the_same_project_gives_the_same_identifier() {
    let first = plan(&applied());
    let second = plan(&applied());

    assert_eq!(first.id(), second.id());
    assert_eq!(first.id().len(), 64);
}

#[test]
fn any_change_gives_another_identifier() {
    let mut edited = applied();
    edit(&mut edited, "CLAUDE.md", |text| {
        text.replace("My notes.", "Mine.")
    });
    let whole = plan(&applied());
    let one = unapplying(&applied(), UnapplyRequest::File("CLAUDE.md")).unwrap();

    assert_ne!(whole.id(), plan(&edited).id());
    assert_ne!(whole.id(), one.id());
}
