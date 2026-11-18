//! An update has a review and an identity: the same inputs give the same identifier, any change
//! another, and planning writes nothing.

use super::{applied, applied_c1, edit, file, library_c1, library_c2, plan, plan_with, values};
use crate::apply::CodeRisk;
use crate::history::tests::memory_files::MemoryProject;
use crate::update::UpdateChange;

fn id_of(
    library: &crate::library::tests::memory_store::MemoryStore,
    project: &MemoryProject,
) -> String {
    plan(library, project).id().to_string()
}

#[test]
fn the_same_inputs_give_the_same_plan_and_identifier() {
    let (first, second) = (
        plan(&library_c2(), &applied_c1()),
        plan(&library_c2(), &applied_c1()),
    );

    assert_eq!(first.id(), second.id());
    assert_eq!(first.id().len(), 64);
    assert_eq!(first.files(), second.files());
    assert_eq!(first.write_plan(), second.write_plan());
}

/// What 0.6 (`ctxm update plan 1`) gave for the same library and project; the plan's other
/// bytes stay the same, only the version tag moved (ADR-022).
const ID_IN_0_6: &str = "8a28c0446a876c07757160d15f9efc9929e7ed5a938ef42d8f5ede79c79b29ae";

#[test]
fn an_identifier_from_0_6_is_never_given_again() {
    assert_ne!(id_of(&library_c2(), &applied_c1()), ID_IN_0_6);
}

#[test]
fn a_changed_library_byte_changes_the_identifier() {
    assert_ne!(
        id_of(&library_c1(), &applied_c1()),
        id_of(&library_c2(), &applied_c1())
    );
}

#[test]
fn a_changed_project_byte_changes_the_identifier() {
    let mut edited = applied_c1();
    edit(&mut edited, "docs/language.md", "Written in go!\n");

    assert_ne!(
        id_of(&library_c2(), &edited),
        id_of(&library_c2(), &applied_c1())
    );
}

#[test]
fn changed_values_change_the_identifier() {
    let project = applied_c1();
    let zig = plan_with(&library_c2(), &project, &values(&[("lang", "zig")])).unwrap();

    assert_ne!(zig.id(), plan(&library_c2(), &project).id());
}

#[test]
fn planning_writes_nothing() {
    let mut project = applied_c1();
    edit(&mut project, "CLAUDE.md", "# Rules\n\nMine.\n");
    let paths: Vec<String> = project.paths().iter().map(|p| p.to_string()).collect();
    let lock = project.text(".ctxm/ctxm.lock");

    plan(&library_c2(), &project);

    assert_eq!(project.paths(), paths);
    assert_eq!(project.text(".ctxm/ctxm.lock"), lock);
    assert_eq!(project.text("CLAUDE.md").unwrap(), "# Rules\n\nMine.\n");
}

#[test]
fn a_new_code_running_file_is_marked_and_counted_as_in_an_apply() {
    let base = library_c1();
    let template = format!(
        "{}\n[[entry]]\nfragment = \"envrc\"\ntarget = \".envrc\"\n",
        super::TEMPLATE
    );
    let with_envrc = library_c1()
        .with_template("go", &template)
        .with_fragment_bytes("envrc", b"use flake\n");

    let plan = plan(&with_envrc, &applied(&base, MemoryProject::default()));

    let envrc = file(&plan, ".envrc");
    assert_eq!(envrc.change, UpdateChange::Create);
    assert_eq!(envrc.risks, vec![CodeRisk::Envrc]);
    assert_eq!(plan.code_running_changes(), 1);
}
