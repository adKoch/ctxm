//! TSK-171: a template a draft drops always leaves the project, as `unapply --template` takes it
//! out (REQ-009 §6.2): a file only it wrote that the owner edited or deleted stays as the owner
//! left it and is no longer managed, and nothing of it comes back on a later update.

use super::applying::without_nix;
use super::applying_kept::update_to_c2;
use super::applying_setup::{
    applied_draft, history_of, new_project, owners_nix_rule_applied_and_edited, NIX_RULE,
};
use super::preview_library::{preview_at, previewed, C1};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::update::UpdateChange;

/// The owner's nix rule file, with nix's line rewritten by the owner: its original cannot be
/// given back without losing the owner's line, so an unapply would hold it.
fn owners_nix_rule_rewritten() -> MemoryProject {
    let mut project = owners_nix_rule_applied_and_edited();
    let text = project.text(NIX_RULE).unwrap();
    let rewritten = text.replace("Nix rule.", "Nix rule, mine now.");
    written(
        &mut project,
        FileChange::write(NIX_RULE, rewritten.into_bytes(), false),
    );
    project
}

fn written(project: &mut MemoryProject, change: FileChange) {
    let plan = WritePlan::new(vec![change]).unwrap();
    project.write_all(&plan).unwrap();
}

/// `project` with the draft without nix applied: the file kept, only game-code left in the lock,
/// and no file naming nix.
fn nix_dropped(project: &mut MemoryProject) {
    let draft = without_nix(project);
    let plan = applied_draft(project, &draft, C1);
    let kept = plan
        .plan()
        .files()
        .iter()
        .find(|file| file.path == NIX_RULE);
    assert_eq!(kept.unwrap().change, UpdateChange::Keep);
    let history = history_of(project);
    let names: Vec<&str> = history.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["game-code"]);
    assert!(history
        .files
        .iter()
        .all(|managed| !managed.belongs_to("nix")));
    assert!(history.file(NIX_RULE).is_none());
}

#[test]
fn a_file_with_an_original_the_owner_edited_stays_as_edited_and_unmanaged() {
    let mut project = owners_nix_rule_rewritten();
    let edited = project.text(NIX_RULE).unwrap();

    nix_dropped(&mut project);

    assert_eq!(project.text(NIX_RULE).unwrap(), edited);
    let copies = project
        .paths()
        .into_iter()
        .filter(|path| path.contains("rules/nix.md"));
    assert_eq!(copies.collect::<Vec<_>>(), [NIX_RULE]);
}

#[test]
fn a_file_only_nix_created_that_the_owner_edited_stays_as_edited() {
    let mut project = new_project();
    let edited = project.text(NIX_RULE).unwrap() + "Owner's line.\n";
    written(
        &mut project,
        FileChange::write(NIX_RULE, edited.clone().into_bytes(), false),
    );

    nix_dropped(&mut project);

    assert_eq!(project.text(NIX_RULE).unwrap(), edited);
}

#[test]
fn a_file_with_an_original_the_owner_deleted_stays_deleted() {
    let mut project = owners_nix_rule_applied_and_edited();
    written(&mut project, FileChange::remove(NIX_RULE));

    nix_dropped(&mut project);

    assert_eq!(project.text(NIX_RULE), None);
}

#[test]
fn nothing_of_the_dropped_template_comes_back_on_a_later_update() {
    let mut project = owners_nix_rule_rewritten();
    nix_dropped(&mut project);

    let plan = update_to_c2(&project);

    assert!(plan.files().iter().all(|file| file.path != NIX_RULE));
    let claude = plan.files().iter().find(|file| file.path == "CLAUDE.md");
    let claude = String::from_utf8(claude.unwrap().content.clone().unwrap()).unwrap();
    assert!(
        !claude.contains("Nix") && claude.contains("Use ECS and tests."),
        "{claude}"
    );
    assert_eq!(plan.history().templates.len(), 1);
}

#[test]
fn the_preview_shows_the_edited_file_kept_as_it_is_and_no_longer_managed() {
    let project = owners_nix_rule_rewritten();

    let preview = preview_at(&project, &without_nix(&project), C1);

    let kept = previewed(&preview, NIX_RULE);
    assert_eq!(kept.file.change, UpdateChange::Keep);
    assert_eq!(kept.file.content, kept.file.before);
    assert!(!kept.managed);
    assert!(previewed(&preview, "CLAUDE.md").managed);
}
