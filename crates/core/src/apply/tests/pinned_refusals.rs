//! REQ-010 A1.3, A1.4, D7: what choosing a template's pin refuses, and in which words.

use super::pinned::applying;
use crate::apply::{choose_pin, ApplyError};
use crate::history::tests::memory_files::MemoryProject;
use crate::library::tests::memory_library::SHARED_PREFIX;
use crate::library::tests::pinned_templates_support::PinnedTemplates;
use crate::library::tests::version_support::version;
use crate::library::{CommitPin, CommitProblem, LibraryError, PinOrigin};
use crate::update::UpdateTo;

// catches: a template without releases applied at the library as it is now, or refused in words
// that do not say how to release it or pin a commit (D7).
#[test]
fn a_template_never_released_is_refused_naming_release_and_commit() {
    let library = PinnedTemplates::new();
    let refused = applying(
        &library,
        &MemoryProject::default(),
        "lone",
        UpdateTo::Latest,
    )
    .unwrap_err();
    assert_eq!(refused, ApplyError::NeverReleased("lone".to_string()));
    let words = refused.to_string();
    assert!(
        words.contains("ctxm template release") && words.contains("--commit <id>"),
        "{words}"
    );
}

// catches: a name the library does not hold (a typo) refused as never released, advising a
// release that cannot work, or as an unknown version, instead of as an unknown template.
#[test]
fn a_name_the_library_does_not_hold_is_an_unknown_template_at_the_latest_and_at_a_version() {
    let library = PinnedTemplates::new();
    let unknown = ApplyError::Library(LibraryError::UnknownTemplate {
        template: "codign".to_string(),
        linked_from: None,
    });
    for to in [UpdateTo::Latest, UpdateTo::Version(version("2.0"))] {
        let refused = applying(&library, &MemoryProject::default(), "codign", to).unwrap_err();
        assert_eq!(refused, unknown);
        assert!(!refused.to_string().contains("release"), "{refused}");
    }
}

// catches: a version without a release applied at another one, or at the library as it is now.
#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Version(version("9.9"));
    let refused = choose_pin(library.library(), "coding", &to).unwrap_err();
    let ApplyError::Library(LibraryError::UnknownVersion { .. }) = refused else {
        panic!("not refused as an unknown version: {refused}");
    };
}

// catches: a revision expression taken as a commit, so the pin moves with the branch.
#[test]
fn a_branch_or_revision_is_not_a_commit() {
    let library = PinnedTemplates::new();
    let to = UpdateTo::Commit("HEAD~1".to_string());
    let refused = choose_pin(library.library(), "coding", &to).unwrap_err();
    let pin = CommitPin {
        template: "coding",
        commit: "HEAD~1",
        origin: PinOrigin::Asked,
    };
    let unknown = ApplyError::Library(LibraryError::CommitPin(pin.refused(CommitProblem::NotHeld)));
    assert_eq!(refused, unknown);
}

// catches: a commit refusal that names no template, or prints the template's name as it came
// (a line break or an escape sequence a hostile name carries), for an unknown or an ambiguous
// commit (REQ-010 4K: each refused with the template named).
#[test]
fn a_commit_refusal_names_the_template_escaped() {
    let library = PinnedTemplates::new();
    let hostile = "a\nb\u{1b}[31m";
    for commit in ["ffffffff", SHARED_PREFIX] {
        let to = UpdateTo::Commit(commit.to_string());

        let refused = choose_pin(library.library(), hostile, &to).unwrap_err();

        let words = refused.to_string();
        assert!(
            words.starts_with("template `a\\nb\\u{1b}[31m`: "),
            "{words}"
        );
        assert!(
            !words.contains('\n') && !words.contains('\u{1b}'),
            "{words:?}"
        );
    }
}
