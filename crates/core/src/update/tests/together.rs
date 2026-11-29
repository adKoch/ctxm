//! TSK-153: a project with templates `a` and `b` is updated as one whole, so a file both write
//! keeps both templates' parts and the owner's edits.

use super::{builtins, edit, file, text};
use crate::apply::ApplyRequest;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{
    compose_update, load_history, AppliedTemplate, ProjectFiles, TemplatePin, UpdatedFiles,
};
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::Library;
use crate::update::{plan_update, UpdateChange, UpdatePlan, UpdateRequest};

const A_C1: &str = r#"
[[entry]]
fragment = "a.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "only-a.md"
target = "notes/a.md"
"#;

/// A without `notes/a.md`, and writing `shared.md`, which B writes already.
const A_C2: &str = r#"
[[entry]]
fragment = "a.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "shared-a.md"
target = "shared.md"
merge-type = "markdown-merge"
"#;

const B: &str = r#"
[[entry]]
fragment = "b.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "shared-b.md"
target = "shared.md"
merge-type = "markdown-merge"
"#;

const B_SECTION_C1: &str = "# B\n\nFrom b.\n";
const B_SECTION_C2: &str = "# B\n\nFrom b, newer.\n";

/// Both templates at C1.
fn library_c1() -> MemoryStore {
    MemoryStore::default()
        .with_template("a", A_C1)
        .with_template("b", B)
        .with_fragment_bytes("a.md", b"# A\n\nFrom a.\n")
        .with_fragment_bytes("only-a.md", b"only a\n")
        .with_fragment_bytes("b.md", B_SECTION_C1.as_bytes())
        .with_fragment_bytes("shared-a.md", b"# Shared A\n\nFrom a.\n")
        .with_fragment_bytes("shared-b.md", b"# Shared B\n\nFrom b.\n")
}

/// C1 with B's section of CLAUDE.md changed.
fn b_changed() -> MemoryStore {
    library_c1().with_fragment_bytes("b.md", B_SECTION_C2.as_bytes())
}

/// The project with `a` and `b` applied at C1: `a` applied, `b` listed, then both brought in.
fn applied_together() -> MemoryProject {
    let library = library_c1();
    let mut project = MemoryProject::default();
    let values = Default::default();
    let request = ApplyRequest {
        template: "a",
        source: "local",
        commit: "c1c1",
        values: &values,
        project: &builtins(),
    };
    let applied = plan_first_in_any_commit(&library, &project, &request).unwrap();
    project.write_all(applied.write_plan()).unwrap();
    list_b(&mut project);
    let together = update(&library, &project, "c1c1");
    project.write_all(together.write_plan()).unwrap();
    project
}

fn list_b(project: &mut MemoryProject) {
    let mut history = load_history(project).unwrap().unwrap();
    history.templates.push(AppliedTemplate {
        name: "b".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c1c1".to_string()),
    });
    let lock = compose_update(&history.sorted(), &UpdatedFiles::default()).unwrap();
    project.write_all(&lock).unwrap();
}

fn update(library: &MemoryStore, project: &MemoryProject, commit: &str) -> UpdatePlan {
    let values = Default::default();
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit,
        values: &values,
        project: &builtins(),
    };
    plan_update(Library::of(library), project, &request).unwrap()
}

fn templates_of(plan: &UpdatePlan, path: &str) -> Vec<String> {
    plan.history().file(path).unwrap().templates.clone()
}

#[test]
fn the_project_starts_with_both_templates_parts_in_the_shared_file() {
    let project = applied_together();

    let claude = project.text("CLAUDE.md").unwrap();
    assert_eq!(claude, "# A\n\nFrom a.\n\n# B\n\nFrom b.\n");
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(history.file("CLAUDE.md").unwrap().templates, ["a", "b"]);
    assert_eq!(history.file("shared.md").unwrap().templates, ["b"]);
}

#[test]
fn a_shared_file_keeps_both_templates_parts_and_the_owners_edit() {
    let mut project = applied_together();
    let mine = "# A\n\nFrom a.\n\nMy own.\n\n# B\n\nFrom b.\n";
    edit(&mut project, "CLAUDE.md", mine);

    let plan = update(&b_changed(), &project, "c2c2");

    let claude = file(&plan, "CLAUDE.md");
    let expected = "# A\n\nFrom a.\n\nMy own.\n\n# B\n\nFrom b, newer.\n";
    assert_eq!(text(claude.content.as_ref()), expected);
    assert!(!claude.conflicted);
    assert_eq!(templates_of(&plan, "CLAUDE.md"), ["a", "b"]);
}

#[test]
fn every_template_moves_to_the_new_commit() {
    let plan = update(&b_changed(), &applied_together(), "c2c2");

    let templates = plan.history().templates.iter();
    let pins: Vec<(&str, &str)> = templates
        .map(|template| (template.name.as_str(), template.pin.commit()))
        .collect();
    assert_eq!(pins, [("a", "c2c2"), ("b", "c2c2")]);
}

#[test]
fn a_file_only_the_dropping_template_wrote_is_dropped_as_in_0_6() {
    let library = b_changed().with_template("a", A_C2);

    let plan = update(&library, &applied_together(), "c2c2");

    let dropped = file(&plan, "notes/a.md");
    assert_eq!(
        (dropped.change, dropped.content.as_ref()),
        (UpdateChange::Drop, None)
    );
    assert!(plan.history().file("notes/a.md").is_none());
}

#[test]
fn a_file_a_template_joins_lists_both_templates() {
    let library = b_changed().with_template("a", A_C2);

    let plan = update(&library, &applied_together(), "c2c2");

    assert_eq!(templates_of(&plan, "shared.md"), ["b", "a"]);
    let shared = text(file(&plan, "shared.md").content.as_ref());
    assert!(
        shared.contains("From a.") && shared.contains("From b."),
        "{shared}"
    );
}

#[test]
fn the_owners_edit_of_lines_a_template_changes_is_a_conflict() {
    let mut project = applied_together();
    let mine = "# A\n\nFrom a.\n\n# B\n\nFrom me.\n";
    edit(&mut project, "CLAUDE.md", mine);

    let plan = update(&b_changed(), &project, "c2c2");

    let claude = file(&plan, "CLAUDE.md");
    assert!(claude.conflicted);
    assert_eq!(claude.change, UpdateChange::Modify);
    assert!(text(claude.content.as_ref()).contains("<<<<<<< ours\nFrom me.\n"));
    assert_eq!(plan.conflicted_files(), 1);
}
