//! TSK-160: a draft starts from the project's templates, values and pins, or empty, at the
//! library's commit.

use super::preview_library::{applied, C1, C2};
use crate::draft::start_draft;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::TemplatePin;

#[test]
fn a_new_folders_draft_is_empty_at_the_librarys_commit() {
    let draft = start_draft(&MemoryProject::default(), C2).unwrap();

    assert!(draft.instances.is_empty() && draft.values.is_empty() && draft.own.is_empty());
    assert_eq!(draft.commit, C2);
}

// catches: a started draft whose commit is a template's pin (an old release's commit), not the
// library commit it was made at, so a template later added without a pin is reported changed.
#[test]
fn an_applied_projects_draft_has_its_templates_in_order_and_their_pins_at_the_librarys_commit() {
    let mut project = MemoryProject::default();
    applied(&mut project, "nix");
    applied(&mut project, "game-code");

    let draft = start_draft(&project, C2).unwrap();

    assert_eq!(draft.template_labels(), ["nix", "game-code"]);
    let at_c1 = TemplatePin::Commit(C1.to_string());
    let pins: Vec<_> = draft
        .instances
        .iter()
        .map(|i| (i.name.as_str(), i.pin.as_ref().unwrap()))
        .collect();
    assert_eq!(pins, [("nix", &at_c1), ("game-code", &at_c1)]);
    assert_eq!(draft.commit, C2);
}
