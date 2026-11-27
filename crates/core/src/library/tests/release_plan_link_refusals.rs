//! The refusals of planning a release for a link without a version (D6): to a template never
//! released, to no template, and to the template itself. Each sends the case and expects its
//! refusal, with the library as it was.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::refused_plan;
use crate::library::{LibraryError, ReleasePlanError};

// catches: a link without a version to a template never released planned as written, so the
// release follows whatever that template becomes; or the refusal not naming it (D6).
#[test]
fn a_link_without_a_version_to_a_template_never_released_is_refused_naming_it() {
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("game", "[[entry]]\nlink = \"coding\"\n");
    let library = MemoryLibrary::new(content);

    let error = refused_plan(&library, "game", "1.0");

    let unreleased = ReleasePlanError::UnreleasedLink {
        template: "game".to_string(),
        linked: "coding".to_string(),
    };
    assert_eq!(error, unreleased);
    assert!(
        error.to_string().contains("release `coding` first"),
        "{error}"
    );
}

// catches: a link without a version to a template the library does not hold refused with the
// advice to release that template first, which cannot be followed.
#[test]
fn a_link_without_a_version_to_no_template_is_refused_as_unknown() {
    let content = MemoryStore::default().with_template("game", "[[entry]]\nlink = \"ghost\"\n");
    let library = MemoryLibrary::new(content);

    let error = refused_plan(&library, "game", "1.0");

    let unknown = ReleasePlanError::Library(LibraryError::UnknownTemplate {
        template: "ghost".to_string(),
        linked_from: Some("game".to_string()),
    });
    assert_eq!(error, unknown);
}

// catches: a template linking itself without a version before its first release refused with
// the advice to release it first, when releasing it is what is refused: the link is a cycle.
#[test]
fn a_link_without_a_version_to_the_template_itself_is_refused_as_a_cycle() {
    let content = MemoryStore::default().with_template("game", "[[entry]]\nlink = \"game\"\n");
    let library = MemoryLibrary::new(content);

    let error = refused_plan(&library, "game", "1.0");

    let cycle = ReleasePlanError::Library(LibraryError::Cycle {
        path: vec!["game".to_string(), "game".to_string()],
    });
    assert_eq!(error, cycle);
}
