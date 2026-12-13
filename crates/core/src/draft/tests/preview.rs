//! TSK-160: a draft previewed is every file applying it would write, planned at the library's
//! current commit, and nothing is written.

use std::collections::BTreeMap;

use super::preview_library::{
    game_code_edited_by_owner, layer, mark_of, plan_template, preview_at, previewed, C1, C2,
};
use super::{own, stored};
use crate::apply::{Applying, LineMark};
use crate::draft::{start_draft, Draft, DraftInstance};
use crate::history::tests::memory_files::MemoryProject;
use crate::update::UpdateChange;

fn new_game_draft() -> Draft {
    Draft {
        instances: vec![
            DraftInstance::plain("game-code", None),
            DraftInstance::plain("nix", None),
        ],
        values: BTreeMap::new(),
        commit: C1.to_string(),
        own: vec![own("CLAUDE.md", b"# Project\n\nOur rules.\n")],
    }
}

/// The applied project's draft with nix added at the end.
fn adding_nix(project: &MemoryProject) -> Draft {
    let mut draft = start_draft(project, C1).unwrap();
    draft.instances.push(DraftInstance::plain("nix", None));
    draft
}

#[test]
fn a_new_projects_draft_lists_every_file_with_its_content() {
    let preview = preview_at(&MemoryProject::default(), &new_game_draft(), C1);

    let paths: Vec<&str> = preview
        .files
        .iter()
        .map(|file| file.file.path.as_str())
        .collect();
    assert_eq!(
        paths,
        ["CLAUDE.md", ".claude/rules/game.md", ".claude/rules/nix.md"]
    );
    assert!(preview
        .files
        .iter()
        .all(|file| file.file.change == UpdateChange::Create));
    let claude = previewed(&preview, "CLAUDE.md")
        .file
        .content
        .clone()
        .unwrap();
    let expected =
        "# Game code\n\nUse ECS.\n\n# Nix\n\nUse the flake.\n\n# Project\n\nOur rules.\n";
    assert_eq!(String::from_utf8(claude).unwrap(), expected);
}

#[test]
fn a_new_projects_lines_are_marked_by_template_and_own_layer() {
    let preview = preview_at(&MemoryProject::default(), &new_game_draft(), C1);

    let claude = previewed(&preview, "CLAUDE.md");
    assert_eq!(mark_of(claude, "Use ECS."), &layer("game-code"));
    assert_eq!(mark_of(claude, "# Nix"), &layer("nix"));
    assert!(mark_of(claude, "# Project").is_own());
    assert!(mark_of(claude, "Our rules.").is_own());
    let rule = previewed(&preview, ".claude/rules/nix.md");
    assert_eq!(rule.marks, [layer("nix")]);
}

#[test]
fn a_new_folders_draft_previews_what_a_first_apply_writes() {
    let project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let Applying::First(applying) = plan_template(&project, "game-code") else {
        panic!("game-code was not planned as the first template");
    };
    let draft = Draft {
        instances: vec![DraftInstance::plain("game-code", None)],
        own: Vec::new(),
        ..new_game_draft()
    };

    let preview = preview_at(&project, &draft, C1);

    assert_eq!(preview.files.len(), applying.files().len());
    for (shown, applied) in preview.files.iter().zip(applying.files()) {
        let shown = &shown.file;
        assert_eq!(shown.path, applied.path);
        assert_eq!(shown.content.as_ref(), Some(&applied.content));
        assert_eq!(shown.before, applied.before);
        assert_eq!(shown.merge_type, applied.merge_type);
        assert_eq!(shown.executable, applied.executable);
    }
}

#[test]
fn adding_to_an_applied_project_previews_what_applying_writes_today() {
    let project = game_code_edited_by_owner();
    let Applying::Added(applying) = plan_template(&project, "nix") else {
        panic!("nix was not planned as an added template");
    };

    let preview = preview_at(&project, &adding_nix(&project), C1);

    assert_eq!(preview.files.len(), applying.files().len());
    for (shown, applied) in preview.files.iter().zip(applying.files()) {
        assert_eq!(&shown.file, applied);
    }
}

#[test]
fn adding_to_an_applied_project_keeps_the_owners_lines_marked_as_in_the_file() {
    let project = game_code_edited_by_owner();

    let preview = preview_at(&project, &adding_nix(&project), C1);

    let claude = previewed(&preview, "CLAUDE.md");
    assert_eq!(mark_of(claude, "My notes."), &LineMark::Existing);
    assert_eq!(mark_of(claude, "Owner's last word."), &LineMark::Existing);
    assert_eq!(mark_of(claude, "Use ECS."), &layer("game-code"));
    assert_eq!(mark_of(claude, "Use the flake."), &layer("nix"));
    let lines = claude
        .file
        .content
        .as_ref()
        .unwrap()
        .split(|byte| *byte == b'\n');
    assert_eq!(claude.marks.len(), lines.count() - 1);
}

#[test]
fn each_file_shows_its_difference_to_the_file_on_disk() {
    let project = game_code_edited_by_owner();

    let preview = preview_at(&project, &adding_nix(&project), C1);

    let claude = previewed(&preview, "CLAUDE.md").diff();
    assert!(claude.contains(&"+# Nix".to_string()), "{claude:?}");
    let created = previewed(&preview, ".claude/rules/nix.md").diff();
    assert_eq!(created[0], "--- /dev/null");
    assert!(previewed(&preview, ".claude/rules/game.md")
        .diff()
        .is_empty());
}

#[test]
fn a_draft_is_planned_at_the_current_commit_and_says_the_library_changed() {
    let draft = new_game_draft();

    let preview = preview_at(&MemoryProject::default(), &draft, C2);

    assert!(preview.library_changed());
    let claude = previewed(&preview, "CLAUDE.md")
        .file
        .content
        .clone()
        .unwrap();
    assert!(String::from_utf8(claude)
        .unwrap()
        .contains("Use ECS and tests."));
    let same = preview_at(&MemoryProject::default(), &draft, C1);
    assert!(!same.library_changed());
}

#[test]
fn a_preview_writes_nothing() {
    let mut project = game_code_edited_by_owner();
    let draft = adding_nix(&project);
    stored(&mut project, &draft);
    let before = snapshot(&project);

    preview_at(&project, &draft, C2);

    assert_eq!(snapshot(&project), before);
}

fn snapshot(project: &MemoryProject) -> Vec<(String, String, bool)> {
    let paths = project.paths().into_iter().map(str::to_string);
    let files = paths.map(|path| {
        (
            project.text(&path).unwrap(),
            project.is_executable(&path),
            path,
        )
    });
    files
        .map(|(text, executable, path)| (path, text, executable))
        .collect()
}
