//! REQ-010 D8: a draft's pins as `draft.toml` stores them, and what a read refuses.

use super::pinned::draft_of;
use super::{project_with, stored};
use crate::draft::{compose_draft, read_draft, DraftError};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{TemplatePin, DRAFT_PATH};
use crate::library::tests::pinned_templates_support::PinnedTemplates;

#[test]
fn a_pin_is_stored_and_read_back_in_the_locks_form() {
    let library = PinnedTemplates::new();
    let commit = TemplatePin::Commit(library.commits[2].clone());
    let draft = draft_of(
        &library,
        &[
            ("coding", version_pin("2.1-a", &library.commits[1])),
            ("nix", commit),
        ],
    );

    let project = project_with(&draft);

    let text = project.text(DRAFT_PATH).unwrap();
    assert!(
        text.contains("[pins.coding]\nversion = \"2.1-a\"\ncommit = "),
        "{text}"
    );
    assert_eq!(read_draft(&project).unwrap(), Some(draft));
}

#[test]
fn a_template_taken_out_of_a_draft_leaves_no_pin_behind() {
    let library = PinnedTemplates::new();
    let mut draft = draft_of(
        &library,
        &[("nix", version_pin("1.0", &library.commits[0]))],
    );
    draft.templates.retain(|name| name != "nix");
    let mut project = MemoryProject::default();

    stored(&mut project, &draft);

    let read = read_draft(&project).unwrap().unwrap();
    assert!(read.pins.is_empty(), "{:?}", read.pins);
}

#[test]
fn a_pin_that_is_not_a_commit_id_is_refused_on_store_and_on_read() {
    let library = PinnedTemplates::new();
    let draft = draft_of(
        &library,
        &[("coding", TemplatePin::Commit("HEAD~1".to_string()))],
    );
    let on_store = compose_draft(&MemoryProject::default(), &draft).unwrap_err();
    assert!(
        matches!(on_store, DraftError::InvalidPin { .. }),
        "{on_store}"
    );

    let good = draft_of(
        &library,
        &[("coding", TemplatePin::Commit(library.commits[0].clone()))],
    );
    let text = project_with(&good).text(DRAFT_PATH).unwrap();
    let edited = text.replace(&library.commits[0], "HEAD~1");
    let project = MemoryProject::default().with_file(DRAFT_PATH, &edited);
    assert_eq!(read_draft(&project).unwrap_err(), on_store);
}

#[test]
fn a_pin_for_a_template_the_draft_does_not_list_is_refused_on_read() {
    let library = PinnedTemplates::new();
    let draft = draft_of(
        &library,
        &[("coding", TemplatePin::Commit(library.commits[0].clone()))],
    );
    let text = project_with(&draft).text(DRAFT_PATH).unwrap();
    let edited = text.replace("[pins.coding]", "[pins.elsewhere]");
    let project = MemoryProject::default().with_file(DRAFT_PATH, &edited);

    let refused = read_draft(&project).unwrap_err();

    assert_eq!(
        refused,
        DraftError::PinWithoutTemplate("elsewhere".to_string())
    );
}
