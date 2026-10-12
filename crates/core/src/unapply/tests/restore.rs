//! An unapply gives back the originals, with the user's edits where they merge cleanly.

use super::{
    applied, applied_onto, delete, edit, file, history_paths, plan, text, write, CLAUDE_MD,
    NOTES_MD,
};
use crate::history::ProjectFiles;
use crate::unapply::UnapplyChange;

#[test]
fn unedited_files_are_planned_back_to_their_originals() {
    let project = applied();

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert_eq!(text(claude.content.as_ref()), CLAUDE_MD);
    assert!(claude.executable);
    assert_eq!(
        text(file(&plan, "docs/notes.md").content.as_ref()),
        NOTES_MD
    );
    let settings = file(&plan, ".claude/settings.json");
    assert_eq!(settings.change, UnapplyChange::Remove);
    assert_eq!(settings.content, None);
}

#[test]
fn writing_the_plan_leaves_the_originals_and_nothing_of_the_history() {
    let mut project = applied();
    let plan = plan(&project);

    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(project.paths(), vec!["CLAUDE.md", "docs/notes.md"]);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(project.is_executable("CLAUDE.md"));
    assert_eq!(project.text("docs/notes.md").unwrap(), NOTES_MD);
    assert_eq!(plan.history(), None);
}

#[test]
fn an_edit_where_the_template_did_not_touch_is_kept() {
    let mut project = applied();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("My notes.", "My own notes.")
    });

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    let expected = CLAUDE_MD.replace("My notes.", "My own notes.");
    assert_eq!(text(claude.content.as_ref()), expected);
}

#[test]
fn a_file_the_user_already_gave_back_is_released_as_it_is() {
    let mut project = applied();
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), true);
    delete(&mut project, ".claude/settings.json");

    let plan = plan(&project);

    assert_eq!(file(&plan, "CLAUDE.md").change, UnapplyChange::Unchanged);
    let settings = file(&plan, ".claude/settings.json");
    assert_eq!(settings.change, UnapplyChange::Unchanged);
    project.write_all(plan.write_plan()).unwrap();
    assert!(history_paths(&project).is_empty());
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
}

#[test]
fn a_crlf_original_comes_back_with_its_line_endings_and_the_edit() {
    let original = CLAUDE_MD.replace('\n', "\r\n");
    let mut project = applied_onto(&original);
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("My notes.", "My own notes.")
    });

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    let expected = original.replace("My notes.", "My own notes.");
    assert_eq!(text(claude.content.as_ref()), expected);
}

#[test]
fn an_original_with_a_byte_order_mark_keeps_it_first() {
    let original = format!("\u{feff}{CLAUDE_MD}");
    let mut project = applied_onto(&original);
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("My notes.", "My own notes.")
    });

    let plan = plan(&project);

    let expected = original.replace("My notes.", "My own notes.");
    assert_eq!(text(file(&plan, "CLAUDE.md").content.as_ref()), expected);
}

#[test]
fn an_edit_next_to_the_template_part_is_kept_as_a_conflict() {
    let mut project = applied();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("More notes.", "More of my notes.")
    });

    let plan = plan(&project);

    let kept = UnapplyChange::Keep(crate::unapply::KeptReason::Conflict);
    assert_eq!(file(&plan, "CLAUDE.md").change, kept);
}
