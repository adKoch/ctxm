//! TSK-155: taking one template out of a project with several re-plans the others like an
//! update (REQ-009 §2.2, ADR-022 §2); the last one is unapplied as before.

pub(super) mod setup;

use setup::{edit_text, library, plan_out, with_a, with_a_and_b, Unreadable};

use crate::history::{load_history, ProjectFiles};
use crate::unapply::{plan_unapply, UnapplyError, UnapplyRequest, Unapplying};
use crate::update::{UpdateChange, UpdatePlan, UpdatedFile};

fn others(unapplying: Unapplying) -> UpdatePlan {
    match unapplying {
        Unapplying::Others(plan) => plan,
        Unapplying::Last(_) => panic!("planned as the last template"),
    }
}

fn file<'a>(plan: &'a UpdatePlan, path: &str) -> &'a UpdatedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

#[test]
fn the_shared_file_keeps_the_others_section_with_the_owners_edit() {
    let mut project = with_a_and_b();
    edit_text(&mut project, "CLAUDE.md", "From a.", "From a, edited.");

    let plan = others(plan_out(&library(), &project, "b").unwrap());
    project.write_all(plan.write_plan()).unwrap();

    let claude = project.text("CLAUDE.md").unwrap();
    let expected = "# Mine\n\nMy notes.\n\n# A\n\nFrom a, edited.\n\nMore from a.\n";
    assert_eq!(claude, expected);
    assert_eq!(plan.conflicted_files(), 0);
    let history = load_history(&project).unwrap().unwrap();
    let names: Vec<&str> = history.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["a"]);
    assert_eq!(history.file("CLAUDE.md").unwrap().templates, ["a"]);
}

#[test]
fn a_file_only_the_template_replaced_gets_its_original_back() {
    let mut project = with_a_and_b();

    let plan = others(plan_out(&library(), &project, "b").unwrap());
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(file(&plan, ".claude/rules/b.md").change, UpdateChange::Drop);
    assert_eq!(project.text(".claude/rules/b.md").unwrap(), "My rule.\n");
    let history = load_history(&project).unwrap().unwrap();
    assert!(history.file(".claude/rules/b.md").is_none());
}

#[test]
fn a_file_the_template_created_is_removed_with_its_folder() {
    let mut project = with_a_and_b();

    let plan = others(plan_out(&library(), &project, "b").unwrap());
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(file(&plan, ".claude/hooks/b.sh").change, UpdateChange::Drop);
    assert_eq!(project.text(".claude/hooks/b.sh"), None);
    assert!(!project.folders().contains(&".claude/hooks"));
    assert!(load_history(&project).unwrap().unwrap().folders.is_empty());
}

#[test]
fn the_last_template_is_unapplied_as_before_without_the_library() {
    let project = with_a();

    let unapplying = plan_out(&Unreadable, &project, "a").unwrap();

    let Unapplying::Last(plan) = unapplying else {
        panic!("not planned as the last template");
    };
    let before = plan_unapply(&project, UnapplyRequest::Template("a")).unwrap();
    assert_eq!(plan.id(), before.id());
    assert_eq!(plan.write_plan(), before.write_plan());
}

#[test]
fn a_template_the_project_does_not_have_is_refused_by_name() {
    let project = with_a_and_b();

    let error = plan_out(&library(), &project, "c").unwrap_err();

    assert_eq!(error, UnapplyError::NotApplied("c".to_string()));
}

#[test]
fn an_edit_inside_the_section_taken_out_is_planned_as_conflicted() {
    let mut project = with_a_and_b();
    edit_text(&mut project, "CLAUDE.md", "From b.", "From b, edited.");

    let plan = others(plan_out(&library(), &project, "b").unwrap());

    let claude = file(&plan, "CLAUDE.md");
    assert!(claude.conflicted);
    assert_eq!(claude.change, UpdateChange::Modify);
    assert_eq!(plan.conflicted_files(), 1);
    assert!(plan.history().file("CLAUDE.md").unwrap().conflicted);
}

#[test]
fn a_held_original_keeps_the_template_listed() {
    let mut project = with_a_and_b();
    project
        .write_all(&setup::deleting(".claude/rules/b.md"))
        .unwrap();

    let plan = others(plan_out(&library(), &project, "b").unwrap());
    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(file(&plan, ".claude/rules/b.md").change, UpdateChange::Keep);
    let history = load_history(&project).unwrap().unwrap();
    let names: Vec<&str> = history.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(history.file(".claude/rules/b.md").unwrap().templates, ["b"]);
}

#[test]
fn the_identifier_is_the_same_for_the_same_project_and_follows_its_files() {
    let mut project = with_a_and_b();
    let first = others(plan_out(&library(), &project, "b").unwrap());
    let again = others(plan_out(&library(), &project, "b").unwrap());
    edit_text(&mut project, "CLAUDE.md", "My notes.", "My notes, edited.");
    let edited = others(plan_out(&library(), &project, "b").unwrap());

    assert_eq!(first.id(), again.id());
    assert_ne!(first.id(), edited.id());
}
