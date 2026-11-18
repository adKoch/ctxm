//! TSK-160: a draft starts from the project's templates, values and pin, or empty.

use super::preview_library::{applied, C1, C2};
use crate::draft::start_draft;
use crate::history::tests::memory_files::MemoryProject;

#[test]
fn a_new_folders_draft_is_empty_at_the_librarys_commit() {
    let draft = start_draft(&MemoryProject::default(), C2).unwrap();

    assert!(draft.templates.is_empty() && draft.values.is_empty() && draft.own.is_empty());
    assert_eq!(draft.commit, C2);
}

#[test]
fn an_applied_projects_draft_has_its_templates_in_order_and_their_pin() {
    let mut project = MemoryProject::default();
    applied(&mut project, "nix");
    applied(&mut project, "game-code");

    let draft = start_draft(&project, C2).unwrap();

    assert_eq!(draft.templates, ["nix", "game-code"]);
    assert_eq!(draft.commit, C1);
}
