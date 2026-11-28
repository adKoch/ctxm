//! A template added to a draft is held at the pin the user's words name, read there first.

use crate::apply::ApplyError;
use crate::draft::{pin_for_draft, Draft, DraftError};
use crate::history::TemplatePin;
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::library::{Library, LibraryError};
use crate::update::UpdateTo;

// catches: a draft adding a template that was never released with no commit, so the draft holds
// a template no apply can read.
#[test]
fn a_template_never_released_is_refused_without_a_commit() {
    let library = PinnedTemplates::new();

    let refused = pin_for_draft(library.library(), "lone", &UpdateTo::Latest);

    assert!(matches!(refused, Err(ApplyError::NeverReleased(name)) if name == "lone"));
}

// catches: the draft pinned to a version other than the one named, or to the library as it is now.
#[test]
fn a_named_version_is_the_pin_with_its_release_commit() {
    let library = PinnedTemplates::new();

    let pin = pin_for_draft(
        library.library(),
        "coding",
        &UpdateTo::Version(version("2.0")),
    );

    let expected = TemplatePin::Version {
        version: version("2.0"),
        commit: library.commits[0].clone(),
    };
    assert_eq!(pin.unwrap(), expected);
}

// catches: a template taken out of the draft that leaves its pin behind, or an added one that
// is listed without its pin.
#[test]
fn a_template_added_with_its_pin_leaves_with_it() {
    let pin = TemplatePin::Commit("c0ffee1".to_string());
    let mut draft = Draft::default();

    draft.add_template("nix".to_string(), pin.clone()).unwrap();
    assert_eq!(draft.templates, ["nix"]);
    assert_eq!(draft.pins.get("nix"), Some(&pin));

    assert!(draft.lists_template("nix"));
    draft.remove_template("nix").unwrap();
    assert!(draft.templates.is_empty() && draft.pins.is_empty());
    assert!(!draft.lists_template("nix"));
}

// catches: a template added at a commit pin it cannot be read at (here, absent there) that the
// draft stores, so the next preview or apply is the first to refuse it.
#[test]
fn a_template_that_does_not_read_at_its_pin_is_refused() {
    let at_first = MemoryLibrary::new(MemoryStore::default());
    let first = at_first.commit();
    let now = MemoryStore::default()
        .with_template(
            "lone",
            "[[entry]]\nfragment = \"lone.txt\"\ntarget = \"lone.txt\"\n",
        )
        .with_fragment_bytes("lone.txt", b"lone");
    let releases = at_first.with_commit(now.clone());
    let library = Library {
        store: &now,
        releases: &releases,
    };

    let refused = pin_for_draft(library, "lone", &UpdateTo::Commit(first));

    let unknown = LibraryError::UnknownTemplate {
        template: "lone".to_string(),
        linked_from: None,
    };
    assert!(matches!(refused, Err(ApplyError::Library(error)) if error == unknown));
}

// catches: a template added twice, listed twice in the draft, or a refused add that still
// changes the draft.
#[test]
fn a_template_the_draft_lists_already_is_refused_and_the_draft_kept() {
    let mut draft = Draft::default();
    draft
        .add_template(
            "nix".to_string(),
            TemplatePin::Commit("c0ffee1".to_string()),
        )
        .unwrap();
    let before = draft.clone();

    let refused = draft.add_template(
        "nix".to_string(),
        TemplatePin::Commit("c0ffee2".to_string()),
    );

    assert_eq!(refused, Err(DraftError::AlreadyListed("nix".to_string())));
    assert_eq!(draft, before);
}

// catches: taking a template out of a draft that does not list it passing silently, as the CLI's
// own check once did before the refusal moved into the core.
#[test]
fn a_template_the_draft_does_not_list_is_refused_and_the_draft_stays() {
    let mut draft = Draft::default();
    let pin = TemplatePin::Commit("c0ffee1".to_string());
    draft.add_template("nix".to_string(), pin).unwrap();
    let before = draft.clone();

    let refused = draft.remove_template("go");

    assert_eq!(refused, Err(DraftError::NotListed("go".to_string())));
    assert_eq!(draft, before);
}
