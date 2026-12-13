//! REQ-010 D8: a draft's pins as `draft.toml` stores them, in which format version, and what a
//! read refuses.

use super::pinned::draft_of;
use super::{project_with, stored};
use crate::draft::{compose_draft, read_draft, DraftError};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{TemplatePin, DRAFT_PATH};
use crate::library::tests::pinned_templates_support::PinnedTemplates;

// catches: a pin stored in another form than the lock's, or one that does not read back as it
// was stored.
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

// catches: a draft with pins stored as format 1, which a ctxm of before pins reports as an
// invalid file instead of a newer format; or a draft without pins stored as format 2, which
// such a ctxm could have read.
#[test]
fn a_draft_with_a_pin_is_stored_as_format_2_and_one_without_as_format_1() {
    let library = PinnedTemplates::new();
    let pinned = draft_of(
        &library,
        &[("coding", version_pin("2.0", &library.commits[0]))],
    );

    let with_pin = project_with(&pinned).text(DRAFT_PATH).unwrap();
    let without = project_with(&draft_of(&library, &[]))
        .text(DRAFT_PATH)
        .unwrap();

    assert!(with_pin.starts_with("version = 2\n"), "{with_pin}");
    assert!(without.starts_with("version = 1\n"), "{without}");
}

// catches: a format 1 draft read with pins, a key that format never had.
#[test]
fn a_format_1_draft_that_holds_pins_is_refused_as_needing_format_2() {
    let library = PinnedTemplates::new();
    let pinned = draft_of(
        &library,
        &[("coding", TemplatePin::Commit(library.commits[0].clone()))],
    );
    let text = project_with(&pinned).text(DRAFT_PATH).unwrap();
    let edited = text.replacen("version = 2", "version = 1", 1);
    let project = MemoryProject::default().with_file(DRAFT_PATH, &edited);

    let refused = read_draft(&project).unwrap_err();

    let expected = DraftError::NeedsVersion {
        key: "pins",
        version: 2,
    };
    assert_eq!(refused, expected);
}

// catches: a pin left in `draft.toml` after its template was taken out of the draft.
#[test]
fn a_template_taken_out_of_a_draft_leaves_no_pin_behind() {
    let library = PinnedTemplates::new();
    let mut draft = draft_of(
        &library,
        &[("nix", version_pin("1.0", &library.commits[0]))],
    );
    draft.instances.retain(|item| item.name != "nix");
    let mut project = MemoryProject::default();

    stored(&mut project, &draft);

    let read = read_draft(&project).unwrap().unwrap();
    assert!(
        read.instances.iter().all(|i| i.pin.is_none()),
        "{:?}",
        read.instances
    );
}

// catches: a store refused for the pin of a template taken out of the draft, a pin that is
// dropped and never planned.
#[test]
fn a_bad_pin_of_a_template_taken_out_does_not_refuse_the_store() {
    let library = PinnedTemplates::new();
    let mut draft = draft_of(
        &library,
        &[("nix", TemplatePin::Commit("HEAD~1".to_string()))],
    );
    draft.instances.retain(|item| item.name != "nix");

    let read = read_draft(&project_with(&draft)).unwrap().unwrap();

    assert!(
        read.instances.iter().all(|i| i.pin.is_none()),
        "{:?}",
        read.instances
    );
}

// catches: a pin by a branch or revision stored or read, so the template moves with it.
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

// catches: a hand-edited pin for a template the draft does not list read without a word.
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
