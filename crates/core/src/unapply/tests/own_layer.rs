//! TSK-169: unapplying every template of a project with an own layer leaves the own parts in the
//! files as plain text, and nothing of ctxm (REQ-009 §2a.8).

mod defaults;
mod leaving_default;
mod setup;

use setup::{applied, unapplied, OWN_RULE};

use super::taking_out::setup::{deleting, edit_text};
use super::{file, history_paths, write};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles, OWN_LAYER_PATH};
use crate::unapply::{KeptReason, UnapplyChange, UnapplyRequest};

const PLAIN_CLAUDE: &str = "# Mine\n\nMy notes.\n\n# Project\n\nOur rules for demo, core.\n";

#[test]
fn the_last_template_out_keeps_the_own_parts_as_plain_text() {
    let mut project = applied(&["a"]);

    unapplied(&mut project, UnapplyRequest::Template("a"));

    assert_eq!(project.text("CLAUDE.md").unwrap(), PLAIN_CLAUDE);
    assert_eq!(project.text(OWN_RULE).unwrap(), "Project rule.\n");
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}

#[test]
fn every_template_out_keeps_the_own_parts_as_plain_text() {
    let mut project = applied(&["a", "b"]);

    unapplied(&mut project, UnapplyRequest::Everything);

    assert_eq!(project.text("CLAUDE.md").unwrap(), PLAIN_CLAUDE);
    assert_eq!(project.text(OWN_RULE).unwrap(), "Project rule.\n");
    assert_eq!(project.text(".claude/rules/b.md"), None);
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}

#[test]
fn the_owners_edits_stay_beside_the_own_parts() {
    let mut project = applied(&["a"]);
    edit_text(&mut project, "CLAUDE.md", "My notes.", "My notes, edited.");
    edit_text(
        &mut project,
        OWN_RULE,
        "Project rule.",
        "Project rule, edited.",
    );

    let plan = unapplied(&mut project, UnapplyRequest::Template("a"));

    let expected = PLAIN_CLAUDE.replace("My notes.", "My notes, edited.");
    assert_eq!(project.text("CLAUDE.md").unwrap(), expected);
    assert_eq!(project.text(OWN_RULE).unwrap(), "Project rule, edited.\n");
    assert_eq!(file(&plan, OWN_RULE).change, UnapplyChange::Unchanged);
    assert!(load_history(&project).unwrap().is_none());
}

#[test]
fn a_held_file_keeps_its_own_part_and_the_rest_of_the_layer_goes() {
    let mut project = applied(&["a"]);
    project.write_all(&deleting("CLAUDE.md")).unwrap();

    let plan = unapplied(&mut project, UnapplyRequest::Template("a"));

    let claude = file(&plan, "CLAUDE.md").change;
    assert_eq!(claude, UnapplyChange::Keep(KeptReason::Deleted));
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(history.file("CLAUDE.md").unwrap().templates, ["a", "."]);
    assert!(history.file(OWN_RULE).is_none());
    let own_toml = project.text(OWN_LAYER_PATH).unwrap();
    assert!(own_toml.contains("CLAUDE.md") && !own_toml.contains(OWN_RULE));
    let history_files = history_paths(&project);
    assert!(!history_files
        .iter()
        .any(|path| path.ends_with("project.md")));
}

#[test]
fn a_project_without_an_own_layer_plans_as_before() {
    let mut project = super::taking_out::setup::with_a();

    let plan = unapplied(&mut project, UnapplyRequest::Template("a"));

    let mut changed = plan
        .write_plan()
        .changes()
        .iter()
        .map(|change| &change.path);
    assert!(!changed.any(|path| path.starts_with(".ctxm/own")));
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}

/// `applied` with CLAUDE.md deleted, the last template out (CLAUDE.md held), then the owner's
/// file put back as the apply left it: the held file is settled.
fn held_then_settled() -> MemoryProject {
    let mut project = applied(&["a"]);
    let applied_claude = project.text("CLAUDE.md").unwrap();
    project.write_all(&deleting("CLAUDE.md")).unwrap();
    unapplied(&mut project, UnapplyRequest::Template("a"));
    write(&mut project, "CLAUDE.md", applied_claude.as_bytes(), false);
    project
}

#[test]
fn a_held_file_unapplied_later_keeps_its_own_part_and_ctxm_leaves() {
    let mut project = held_then_settled();

    unapplied(&mut project, UnapplyRequest::File("CLAUDE.md"));

    assert_eq!(project.text("CLAUDE.md").unwrap(), PLAIN_CLAUDE);
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}

#[test]
fn a_held_files_original_taken_back_later_leaves_nothing_of_ctxm() {
    let mut project = held_then_settled();

    unapplied(&mut project, UnapplyRequest::TakeOriginal("CLAUDE.md"));

    assert_eq!(project.text("CLAUDE.md").unwrap(), "# Mine\n\nMy notes.\n");
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}
