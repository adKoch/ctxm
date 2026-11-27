//! TSK-169: a template taken out of several always leaves (REQ-009 §6.2): a file only it wrote
//! that the owner edited or deleted stays as the owner left it and is no longer managed.

use super::setup::{builtins, deleting, edit_text, library, plan_out, with_a_and_b};
use super::{file, others};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::library::Library;
use crate::update::{plan_update, UpdateChange, UpdateRequest};

const RULE: &str = ".claude/rules/b.md";

/// `project` after `b` was taken out, the plan written.
fn taken_out(mut project: MemoryProject) -> MemoryProject {
    let plan = others(plan_out(&library(), &project, "b").unwrap());
    assert_eq!(file(&plan, RULE).change, UpdateChange::Keep);
    assert!(plan.history().file(RULE).is_none());
    project.write_all(plan.write_plan()).unwrap();
    project
}

fn template_names(project: &MemoryProject) -> Vec<String> {
    let history = load_history(project).unwrap().unwrap();
    history.templates.into_iter().map(|t| t.name).collect()
}

#[test]
fn a_file_only_it_wrote_that_the_owner_edited_stays_as_edited_and_unmanaged() {
    let mut project = with_a_and_b();
    edit_text(&mut project, RULE, "Rule of b.", "Rule of b, mine now.");
    let edited = project.text(RULE).unwrap();

    let project = taken_out(project);

    assert_eq!(project.text(RULE).unwrap(), edited);
    assert_eq!(template_names(&project), ["a"]);
    let history = load_history(&project).unwrap().unwrap();
    assert!(history.files.iter().all(|managed| !managed.belongs_to("b")));
    let copies = project
        .paths()
        .into_iter()
        .filter(|path| path.contains("rules/b.md"));
    assert_eq!(copies.collect::<Vec<_>>(), [RULE]);
}

#[test]
fn a_file_only_it_wrote_that_the_owner_deleted_stays_deleted() {
    let mut project = with_a_and_b();
    project.write_all(&deleting(RULE)).unwrap();

    let project = taken_out(project);

    assert_eq!(project.text(RULE), None);
    assert_eq!(template_names(&project), ["a"]);
}

#[test]
fn nothing_of_it_comes_back_on_a_later_update() {
    let mut project = with_a_and_b();
    edit_text(&mut project, RULE, "Rule of b.", "Rule of b, mine now.");
    let project = taken_out(project);
    let newer = library().with_fragment_bytes("a.md", b"# A\n\nFrom a, newer.\n");

    let (values, project_builtins) = (Default::default(), builtins());
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit: "c2c2",
        values: &values,
        project: &project_builtins,
    };
    let plan = plan_update(Library::of(&newer), &project, &request).unwrap();

    let paths: Vec<&str> = plan
        .files()
        .iter()
        .map(|planned| planned.path.as_str())
        .collect();
    assert_eq!(paths, ["CLAUDE.md"]);
    let claude = file(&plan, "CLAUDE.md").content.as_deref().unwrap();
    assert!(!String::from_utf8_lossy(claude).contains("From b."));
    assert_eq!(plan.history().templates.len(), 1);
}
