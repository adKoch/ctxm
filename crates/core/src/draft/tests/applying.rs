//! TSK-167: applying a draft writes what its preview showed, makes the draft the project's setup
//! and removes it; a draft that left a template out gives its files back.

use super::applying_setup::{
    applied_draft, game_setup, history_of, new_project, owners_nix_rule_applied_and_edited,
    NIX_RULE,
};
use super::preview_library::{builtins, library, planned_at, preview_at, C1, C2};
use super::project_with;
use crate::draft::{read_draft, start_draft, Draft};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{own_layer_content_path, read_own_layer, ProjectFiles};
use crate::library::Library;
use crate::unapply::{plan_unapplying, TakeOut, Unapplying};
use crate::update::{UpdateChange, UpdatePlan, UpdatedFile};

#[test]
fn a_new_project_from_a_draft_is_written_as_its_preview_showed_and_the_draft_is_gone() {
    let mut project = project_with(&game_setup());
    let preview = preview_at(&project, &game_setup(), C1);

    applied_draft(&mut project, &game_setup(), C1);

    for previewed in &preview.files {
        let written = project.read(&previewed.file.path).unwrap();
        assert_eq!(written.map(|file| file.bytes), previewed.file.content);
    }
    assert!(read_draft(&project).unwrap().is_none());
    let names: Vec<String> = history_of(&project)
        .templates
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["game-code", "nix"]);
}

#[test]
fn the_lock_marks_the_own_layers_files_and_its_fragments_stay_in_ctxm() {
    let project = new_project();

    let history = history_of(&project);

    let claude = &history.file("CLAUDE.md").unwrap().templates;
    assert_eq!(claude, &["game-code", "nix", "."]);
    let rule = &history.file(".claude/rules/project.md").unwrap().templates;
    assert_eq!(rule, &["."]);
    assert_eq!(
        read_own_layer(&project, &history_of(&project)).unwrap(),
        game_setup().own
    );
    assert_eq!(start_draft(&project, C1).unwrap().own, game_setup().own);
}

#[test]
fn a_preview_and_the_plan_applying_it_have_one_identifier() {
    let project = project_with(&game_setup());

    let preview = preview_at(&project, &game_setup(), C1);
    let plan = planned_at(&project, &game_setup(), C1);

    assert_eq!(plan.plan().id(), preview.id);
}

/// The applied project's draft without nix, with another value.
pub(super) fn without_nix(project: &MemoryProject) -> Draft {
    let mut draft = start_draft(project, C1).unwrap();
    draft.templates.retain(|name| name != "nix");
    draft.values = [("engine".to_string(), "godot".to_string())].into();
    draft
}

fn nix_taken_out(project: &MemoryProject) -> UpdatePlan {
    let (project_builtins, template) = (builtins(), "nix");
    let request = TakeOut {
        template,
        project: &project_builtins,
    };
    match plan_unapplying(Library::of(&library()), project, &request).unwrap() {
        Unapplying::Others(plan) => plan,
        Unapplying::Last(_) => panic!("nix is not the last template"),
    }
}

fn file_of<'a>(plan: &'a UpdatePlan, path: &str) -> &'a UpdatedFile {
    let found = plan.files().iter().find(|file| file.path == path);
    found.unwrap_or_else(|| panic!("no planned file {path}"))
}

#[test]
fn a_template_the_draft_left_out_is_given_back_as_unapply_template_gives_it_back() {
    let mut project = new_project();
    let draft = without_nix(&project);
    let unapplied = nix_taken_out(&project);

    let plan = applied_draft(&mut project, &draft, C1);

    let given_back = file_of(plan.plan(), NIX_RULE);
    assert_eq!(given_back, file_of(&unapplied, NIX_RULE));
    assert_eq!(given_back.change, UpdateChange::Drop);
    assert_eq!(project.text(NIX_RULE), None);
    let history = history_of(&project);
    let names: Vec<&str> = history.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["game-code"]);
    assert_eq!(history.values, draft.values);
}

/// An update would keep the file the owner edited as it is; unapply gives the original back
/// with the owner's line merged in.
#[test]
fn an_edited_original_of_a_template_left_out_comes_back_with_the_owners_edit() {
    let mut project = owners_nix_rule_applied_and_edited();
    let draft = without_nix(&project);
    let unapplied = nix_taken_out(&project);

    let plan = applied_draft(&mut project, &draft, C1);

    let given_back = file_of(plan.plan(), NIX_RULE);
    assert_eq!(given_back, file_of(&unapplied, NIX_RULE));
    assert_eq!(given_back.change, UpdateChange::Drop);
    let text = project.text(NIX_RULE).unwrap();
    assert!(text.contains("My nix notes.") && text.contains("Owner's line."));
    assert!(!text.contains("Nix rule."), "{text}");
}

#[test]
fn an_own_fragment_the_draft_left_out_is_given_back_and_its_content_removed() {
    let mut project = new_project();
    let mut draft = start_draft(&project, C1).unwrap();
    draft.own.retain(|fragment| fragment.target == "CLAUDE.md");

    applied_draft(&mut project, &draft, C1);

    let rule = ".claude/rules/project.md";
    assert_eq!(project.text(rule), None);
    assert_eq!(project.text(&own_layer_content_path(rule)), None);
    assert!(history_of(&project).file(rule).is_none());
    assert_eq!(
        read_own_layer(&project, &history_of(&project)).unwrap(),
        draft.own
    );
}

#[test]
fn a_draft_applied_after_the_library_moved_says_so_and_has_another_identifier() {
    let project = project_with(&game_setup());
    let preview = preview_at(&project, &game_setup(), C1);

    let plan = planned_at(&project, &game_setup(), C2);

    assert!(plan.library_changed());
    assert_ne!(plan.plan().id(), preview.id);
}

#[test]
fn a_draft_applied_after_the_project_changed_has_another_identifier() {
    let project = project_with(&game_setup());
    let preview = preview_at(&project, &game_setup(), C1);
    let project = project.with_file("CLAUDE.md", "# Mine\n");

    let plan = planned_at(&project, &game_setup(), C1);

    assert!(!plan.library_changed());
    assert_ne!(plan.plan().id(), preview.id);
}
