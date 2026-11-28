//! Flattening and the lineage agree on whether a template is broken when a link names a version
//! its template has no release of, wherever that link is met: after the template was reached by
//! another link (a diamond), and where the link also leads back into its own template (a cycle).
//! The version is looked up first in both (`reading::locate_link`).

use super::changed_since_release::ChangedSinceRelease;
use super::memory_store::MemoryStore;
use super::versioned_links::lineage_of;
use crate::library::{flatten, Library, LibraryError, TemplateReference};

fn unknown_version(reference: &str, linked_from: &str) -> LibraryError {
    LibraryError::UnknownVersion {
        reference: TemplateReference::parse(reference).unwrap(),
        linked_from: Some(linked_from.to_string()),
    }
}

/// Flattening's refusal, and the lineage's problem, of `template`.
fn both_problems(library: Library<'_>, template: &str) -> (LibraryError, Option<LibraryError>) {
    let refused = flatten(library, template).unwrap_err();
    (refused, lineage_of(library, template).problem)
}

// catches: the lineage skipping a link to a template it walked already, so `coding@9.9` after
// `coding@2.0` shows as healthy where flattening refuses it.
#[test]
fn a_missing_version_of_a_template_linked_before_at_another_version_is_a_problem_in_both() {
    let text = "[[entry]]\nlink = \"coding@2.0\"\n[[entry]]\nlink = \"coding@9.9\"\n";
    let library = ChangedSinceRelease::new().with_template("twice", text);

    let (refused, problem) = both_problems(library.library(), "twice");

    assert_eq!(refused, unknown_version("coding@9.9", "twice"));
    assert_eq!(problem, Some(refused));
}

// catches: the same skip when the first link reaches the template through another template.
#[test]
fn a_missing_version_of_a_template_reached_before_through_another_is_a_problem_in_both() {
    let text = "[[entry]]\nlink = \"game\"\n[[entry]]\nlink = \"coding@9.9\"\n";
    let library = ChangedSinceRelease::new().with_template("through", text);

    let (refused, problem) = both_problems(library.library(), "through");

    assert_eq!(refused, unknown_version("coding@9.9", "through"));
    assert_eq!(problem, Some(refused));
}

// catches: the same skip when the missing version is the one met through another template.
#[test]
fn a_missing_version_met_through_another_template_after_a_release_is_a_problem_in_both() {
    let text = "[[entry]]\nlink = \"coding@2.0\"\n[[entry]]\nlink = \"ahead\"\n";
    let library = ChangedSinceRelease::new().with_template("later", text);

    let (refused, problem) = both_problems(library.library(), "later");

    assert_eq!(refused, unknown_version("coding@9.9", "ahead"));
    assert_eq!(problem, Some(refused));
}

// catches: the lineage checking for a cycle before the version, so it reports a cycle where
// flattening refuses the version.
#[test]
fn a_template_linking_a_missing_version_of_itself_is_refused_for_the_version_in_both() {
    let text = "[[entry]]\nlink = \"coding@9.9\"\n";
    let store = MemoryStore::default()
        .with_template("coding", text)
        .with_template("game", "[[entry]]\nlink = \"coding\"\n");

    for template in ["coding", "game"] {
        let (refused, problem) = both_problems(Library::of(&store), template);

        assert_eq!(
            refused,
            unknown_version("coding@9.9", "coding"),
            "{template}"
        );
        assert_eq!(problem, Some(refused), "{template}");
    }
}
