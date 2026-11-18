//! TSK-168: taking every template out of a project at once gives every file its original back,
//! the owner's edits kept where they merge cleanly (REQ-009 §2.2, §2a.8).

use super::taking_out::setup::{edit_text, with_a, with_a_and_b};
use super::{file, history_paths, plan_with_error};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, render_lock, FileChange, ProjectFiles, WritePlan};
use crate::unapply::{plan_unapply, KeptReason, UnapplyChange, UnapplyError, UnapplyRequest};

fn names(project: &MemoryProject) -> Vec<String> {
    let history = load_history(project).unwrap().unwrap();
    history.templates.into_iter().map(|t| t.name).collect()
}

#[test]
fn both_templates_come_out_with_the_owners_edit_kept() {
    let mut project = with_a_and_b();
    edit_text(&mut project, "CLAUDE.md", "My notes.", "My notes, edited.");

    let plan = plan_unapply(&project, UnapplyRequest::Everything).unwrap();
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# Mine\n\nMy notes, edited.\n"
    );
    assert_eq!(project.text(".claude/rules/b.md").unwrap(), "My rule.\n");
    assert_eq!(project.text(".claude/hooks/b.sh"), None);
    assert!(!project.folders().contains(&".claude/hooks"));
    assert!(plan.history().is_none());
    assert!(history_paths(&project).is_empty());
}

#[test]
fn a_clash_inside_a_section_holds_the_file_and_keeps_its_templates_listed() {
    let mut project = with_a_and_b();
    edit_text(&mut project, "CLAUDE.md", "From b.", "From b, edited.");
    let edited = project.text("CLAUDE.md").unwrap();

    let plan = plan_unapply(&project, UnapplyRequest::Everything).unwrap();
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Keep(KeptReason::Conflict));
    assert_eq!(project.text("CLAUDE.md").unwrap(), edited);
    assert_eq!(names(&project), ["a", "b"]);
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(history.files.len(), 1);
    assert_eq!(project.text(".claude/rules/b.md").unwrap(), "My rule.\n");
}

#[test]
fn a_file_only_one_template_holds_keeps_only_that_template_listed() {
    let mut project = with_a_and_b();
    project
        .write_all(&WritePlan::new(vec![FileChange::remove(".claude/rules/b.md")]).unwrap())
        .unwrap();

    let plan = plan_unapply(&project, UnapplyRequest::Everything).unwrap();
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(names(&project), ["b"]);
    assert_eq!(project.text("CLAUDE.md").unwrap(), "# Mine\n\nMy notes.\n");
}

#[test]
fn on_one_template_the_plan_is_the_templates_but_for_its_identifier() {
    let project = with_a();

    let everything = plan_unapply(&project, UnapplyRequest::Everything).unwrap();
    let template = plan_unapply(&project, UnapplyRequest::Template("a")).unwrap();

    assert_eq!(everything.files(), template.files());
    assert_eq!(everything.write_plan(), template.write_plan());
    assert_ne!(everything.id(), template.id());
}

#[test]
fn a_conflicted_file_of_any_template_is_refused() {
    let mut project = with_a_and_b();
    let mut history = load_history(&project).unwrap().unwrap();
    let claude = history.files.iter_mut().find(|f| f.path == "CLAUDE.md");
    claude.unwrap().conflicted = true;
    let lock = render_lock(&history).unwrap().into_bytes();
    let change = FileChange::write(".ctxm/ctxm.lock", lock, false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();

    let error = plan_with_error(&project, UnapplyRequest::Everything);

    assert_eq!(error, UnapplyError::Conflicted("CLAUDE.md".to_string()));
}

#[test]
fn a_project_without_history_has_nothing_to_take_out() {
    let error = plan_with_error(&MemoryProject::default(), UnapplyRequest::Everything);

    assert_eq!(error, UnapplyError::NothingApplied);
}
