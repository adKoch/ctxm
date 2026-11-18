//! TSK-154: a template applied to a project that has templates joins them at the end of the list,
//! and the new whole is planned like an update (REQ-009 §2.1, ADR-022 §1–2).

use super::{builtins, values};
use crate::apply::{plan_applying, ApplyError, ApplyRequest, Applying, CodeRisk};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, FileChange, ProjectFiles, WritePlan};
use crate::library::tests::memory_store::MemoryStore;
use crate::update::{UpdateChange, UpdatePlan, UpdatedFile};

/// `a` and `b` both link `coding`; each adds a section to CLAUDE.md, `b` a rule file and a hook.
fn library() -> MemoryStore {
    let coding = entry("coding.md", ".claude/rules/coding.md", "");
    let a = format!("{}{}", link("coding"), section("a.md"));
    let b = format!(
        "{}{}{}{}",
        link("coding"),
        section("b.md"),
        entry("b-rule.md", ".claude/rules/b.md", ""),
        entry("b-hook.sh", ".claude/hooks/b.sh", "")
    );
    MemoryStore::default()
        .with_template("coding", &coding)
        .with_template("a", &a)
        .with_template("b", &b)
        .with_fragment_bytes("coding.md", b"Write tests.\n")
        .with_fragment_bytes("a.md", b"# A\n\nFrom a.\n")
        .with_fragment_bytes("b.md", b"# B\n\nFrom b.\n")
        .with_fragment_bytes("b-rule.md", b"Rule of b.\n")
        .with_fragment_bytes("b-hook.sh", b"#!/bin/sh\necho b\n")
}

fn link(name: &str) -> String {
    format!("[[entry]]\nlink = \"{name}\"\n")
}

fn section(fragment: &str) -> String {
    entry(fragment, "CLAUDE.md", "merge-type = \"markdown-merge\"\n")
}

fn entry(fragment: &str, target: &str, extra: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"{target}\"\n{extra}")
}

fn plan(project: &MemoryProject, template: &str) -> Result<Applying, ApplyError> {
    let (project_builtins, no_values) = (builtins(), values(&[]));
    let request = ApplyRequest {
        template,
        source: "local",
        commit: "c1",
        values: &no_values,
        project: &project_builtins,
    };
    plan_applying(&library(), project, &request)
}

fn added(project: &MemoryProject, template: &str) -> UpdatePlan {
    match plan(project, template).unwrap() {
        Applying::Added(plan) => plan,
        Applying::First(_) => panic!("`{template}` was planned as a first template"),
    }
}

/// The owner's CLAUDE.md with `a` applied onto it, then edited by the owner.
fn with_a_and_an_edit() -> MemoryProject {
    let mut project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let Applying::First(first) = plan(&project, "a").unwrap() else {
        panic!("`a` was not planned as the first template");
    };
    project.write_all(first.write_plan()).unwrap();
    let edited = project
        .text("CLAUDE.md")
        .unwrap()
        .replace("My notes.", "My notes, edited.");
    let change = FileChange::write("CLAUDE.md", edited.into_bytes(), false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
    project
}

fn with_a_and_b() -> MemoryProject {
    let mut project = with_a_and_an_edit();
    project
        .write_all(added(&project, "b").write_plan())
        .unwrap();
    project
}

fn file<'a>(plan: &'a UpdatePlan, path: &str) -> &'a UpdatedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

#[test]
fn a_second_template_joins_at_the_end_and_keeps_the_owners_edits() {
    let project = with_a_and_b();

    let history = load_history(&project).unwrap().unwrap();
    let names: Vec<&str> = history.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    let claude = project.text("CLAUDE.md").unwrap();
    let expected = "# Mine\n\nMy notes, edited.\n\n# A\n\nFrom a.\n\n# B\n\nFrom b.\n";
    assert_eq!(claude, expected);
    assert_eq!(history.file("CLAUDE.md").unwrap().templates, ["a", "b"]);
    assert_eq!(project.text(".claude/rules/b.md").unwrap(), "Rule of b.\n");
}

#[test]
fn the_added_templates_files_are_created_and_its_hook_is_marked() {
    let plan = added(&with_a_and_an_edit(), "b");

    assert_eq!(
        file(&plan, ".claude/rules/b.md").change,
        UpdateChange::Create
    );
    assert_eq!(file(&plan, ".claude/hooks/b.sh").risks, [CodeRisk::Script]);
    assert_eq!(plan.code_running_changes(), 1);
    assert_eq!(plan.conflicted_files(), 0);
}

#[test]
fn a_shared_layer_is_planned_once_and_lists_both_templates() {
    let plan = added(&with_a_and_an_edit(), "b");

    let coding = ".claude/rules/coding.md";
    let planned = plan.files().iter().filter(|file| file.path == coding);
    assert_eq!(planned.count(), 1);
    assert_eq!(file(&plan, coding).change, UpdateChange::Unchanged);
    assert_eq!(plan.history().file(coding).unwrap().templates, ["a", "b"]);
}

#[test]
fn a_template_in_the_list_points_to_update() {
    let project = with_a_and_b();

    for template in ["a", "b"] {
        let refused = plan(&project, template).unwrap_err();

        assert_eq!(refused, ApplyError::AlreadyApplied(template.to_string()));
        assert!(refused.to_string().contains("ctxm update"));
    }
}

#[test]
fn a_first_template_is_planned_as_by_plan_apply() {
    let project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let (project_builtins, no_values) = (builtins(), values(&[]));
    let request = ApplyRequest {
        template: "a",
        source: "local",
        commit: "c1",
        values: &no_values,
        project: &project_builtins,
    };

    let Applying::First(first) = plan(&project, "a").unwrap() else {
        panic!("`a` was not planned as the first template");
    };

    let direct = crate::apply::plan_apply(&library(), &project, &request).unwrap();
    assert_eq!(first.id(), direct.id());
    assert_eq!(first.files(), direct.files());
}
