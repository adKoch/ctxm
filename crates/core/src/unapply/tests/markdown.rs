//! Scenarios of TSK-042: a Markdown file gets its original back with the user's edits, also an
//! edit right next to the template's part (ADR-016 decision 1).

use super::{applied, applied_from, edit, file, library, plan, text, CLAUDE_MD};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::unapply::{KeptReason, UnapplyChange};

/// A CLAUDE.md with sections of its own, one of which the template adds a line to.
const SECTIONED: &str =
    "# Project\n\nMy notes.\n\n## Commands\n\n- build: make\n\n## Notes\n\nKeep.\n";

fn merged_into_commands() -> MemoryProject {
    let fragment = b"## Commands\n\n- test: make test\n";
    applied_from(
        &library().with_fragment_bytes("claude.md", fragment),
        SECTIONED,
    )
}

#[test]
fn an_edit_on_the_line_before_the_appended_section_is_restored_with_it() {
    let mut project = applied();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("More notes.", "More of my notes.")
    });

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    let expected = CLAUDE_MD.replace("More notes.", "More of my notes.");
    assert_eq!(text(claude.content.as_ref()), expected);
    assert_eq!(project.text("CLAUDE.md").unwrap(), expected);
    assert_eq!(project.text(".ctxm/base/CLAUDE.md"), None);
}

#[test]
fn lines_merged_into_a_users_section_come_out_and_every_edit_stays() {
    let mut project = merged_into_commands();
    edit(&mut project, "CLAUDE.md", |text| {
        let text = text.replace("- build: make\n", "- build: make all\n");
        text.replace("Keep.", "Keep this.")
    });

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    let expected = SECTIONED.replace("- build: make\n", "- build: make all\n");
    assert_eq!(
        text(claude.content.as_ref()),
        expected.replace("Keep.", "Keep this.")
    );
}

#[test]
fn an_edit_of_the_templates_own_line_is_kept_with_the_original_held() {
    let mut project = merged_into_commands();
    edit(&mut project, "CLAUDE.md", |text| {
        text.replace("make test", "cargo test")
    });
    let edited = project.text("CLAUDE.md").unwrap();

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let kept = UnapplyChange::Keep(KeptReason::Conflict);
    assert_eq!(file(&plan, "CLAUDE.md").change, kept);
    assert_eq!(project.text("CLAUDE.md").unwrap(), edited);
    assert_eq!(project.text(".ctxm/base/CLAUDE.md").unwrap(), SECTIONED);
}
