//! Nothing that cannot be given back cleanly is lost: it stays on disk, is reported, and its
//! original stays in `.ctxm/`.

use super::{applied, delete, edit, file, history_paths, plan, write, CLAUDE_MD, NOTES_MD};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::unapply::{KeptReason, UnapplyChange};

const SETTINGS_EDITED: &str = "{\"hooks\": {\"mine\": []}}\n";

/// CLAUDE.md edited inside the template's part, settings.json (created by the apply) edited,
/// docs/notes.md deleted.
fn edited_everywhere() -> MemoryProject {
    let mut project = applied();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("Be brief.", "Be very brief.")
    });
    write(
        &mut project,
        ".claude/settings.json",
        SETTINGS_EDITED.as_bytes(),
        false,
    );
    delete(&mut project, "docs/notes.md");
    project
}

#[test]
fn each_file_that_cannot_be_given_back_is_left_as_it_is_and_reported() {
    let project = edited_everywhere();

    let plan = plan(&project);

    let changes: Vec<_> = plan.kept_files().map(|file| file.change).collect();
    let expected = [
        UnapplyChange::Keep(KeptReason::CreatedAndEdited),
        UnapplyChange::Keep(KeptReason::Conflict),
        UnapplyChange::Keep(KeptReason::Deleted),
    ];
    assert_eq!(changes, expected);
    for kept in plan.kept_files() {
        assert_eq!(kept.content, kept.before, "{}", kept.path);
    }
}

#[test]
fn no_conflict_markers_are_written() {
    let mut project = edited_everywhere();
    let edited = project.text("CLAUDE.md").unwrap();
    let plan = plan(&project);

    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(project.text("CLAUDE.md").unwrap(), edited);
    assert!(!edited.contains("<<<<<<<"));
    assert_eq!(
        project.text(".claude/settings.json").unwrap(),
        SETTINGS_EDITED
    );
    assert_eq!(project.text("docs/notes.md"), None);
}

#[test]
fn originals_not_restored_stay_in_the_history_and_the_rest_goes() {
    let mut project = edited_everywhere();
    let plan = plan(&project);

    project.write_all(plan.write_plan()).unwrap();

    let history = load_history(&project).unwrap().unwrap();
    let managed: Vec<_> = history
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(managed, ["CLAUDE.md", "docs/notes.md"]);
    assert_eq!(history.templates.len(), 1);
    assert_eq!(project.text(".ctxm/base/CLAUDE.md").unwrap(), CLAUDE_MD);
    assert_eq!(project.text(".ctxm/base/docs/notes.md").unwrap(), NOTES_MD);
    assert!(!history_paths(&project)
        .iter()
        .any(|path| path.contains("settings")));
}

#[test]
fn a_held_file_reverted_by_the_user_is_restored_by_the_next_unapply() {
    let mut project = edited_everywhere();
    let first = plan(&project);
    project.write_all(first.write_plan()).unwrap();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("Be very brief.", "Be brief.")
    });

    let second = plan(&project);

    assert_eq!(file(&second, "CLAUDE.md").change, UnapplyChange::Restore);
    project.write_all(second.write_plan()).unwrap();
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    let left: Vec<_> = history_paths(&project);
    assert_eq!(
        left,
        [
            ".ctxm/base/docs/notes.md",
            ".ctxm/ctxm.lock",
            ".ctxm/rendered/docs/notes.md"
        ]
    );
}

#[test]
fn a_file_both_sides_changed_that_is_not_text_is_kept() {
    let mut project = applied();
    write(&mut project, "CLAUDE.md", &[0xff, 0xfe, b'x'], true);
    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Keep(KeptReason::Conflict));
}
