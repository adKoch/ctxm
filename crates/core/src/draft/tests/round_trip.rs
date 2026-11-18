//! A draft read back equals what was stored; no draft reads as none.

use super::{game_draft, own, project_with, stored};
use crate::draft::{read_draft, Draft};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::DRAFT_PATH;

#[test]
fn a_stored_draft_reads_back_equal_with_templates_in_order_and_content_byte_for_byte() {
    let draft = game_draft();
    let project = project_with(&draft);
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

#[test]
fn a_fragment_without_merge_type_or_render_flag_reads_back_without_them() {
    let mut draft = game_draft();
    draft.own[0].merge_type = None;
    draft.own[0].render = false;
    let project = project_with(&draft);
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

#[test]
fn a_draft_with_no_template_and_no_own_fragment_reads_back() {
    let draft = Draft {
        commit: "0123abc".to_string(),
        ..Draft::default()
    };
    let project = project_with(&draft);
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

#[test]
fn a_project_without_a_draft_reads_none_and_nothing_is_written() {
    let project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n");
    assert_eq!(read_draft(&project).unwrap(), None);
    assert_eq!(project.paths(), ["CLAUDE.md"]);
}

#[test]
fn the_draft_and_its_contents_are_stored_inside_ctxm_only() {
    let project = project_with(&game_draft());
    assert_eq!(project.paths(), [DRAFT_PATH, ".ctxm/draft/own/CLAUDE.md"]);
}

#[test]
fn storing_a_changed_draft_removes_the_content_of_a_dropped_fragment() {
    let mut draft = game_draft();
    draft.own.push(own(".claude/rules/project.md", b"Ours.\n"));
    let mut project = project_with(&draft);
    draft.own.remove(1);
    stored(&mut project, &draft);
    assert_eq!(project.paths(), [DRAFT_PATH, ".ctxm/draft/own/CLAUDE.md"]);
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

#[test]
fn the_stored_text_lists_the_templates_in_the_order_they_were_added() {
    let project = project_with(&game_draft());
    let text = project.text(DRAFT_PATH).unwrap();
    assert!(
        text.contains(r#"templates = ["nix", "game-code"]"#),
        "{text}"
    );
}
