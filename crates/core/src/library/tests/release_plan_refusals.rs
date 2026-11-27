//! The refusals of planning a release (REQ-010 §2.2, §3, A1.1, A1.5): each sends the case and
//! expects its refusal, with the library as it was. Links: `release_plan_link_refusals.rs`.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::{coding_changed_since_2_0, plan_on, refused_plan};
use super::version_support::version;
use crate::library::{LibraryError, ReleasePlanError, VersionProblem};

/// `coding` released at the version, then changed.
fn released_and_changed(version_text: &str) -> MemoryLibrary {
    let changed =
        MemoryStore::default().with_template("coding", "[template]\ndescription = \"x\"\n");
    MemoryLibrary::new(MemoryStore::default().with_template("coding", ""))
        .with_release("coding", version_text, 100)
        .with_commit(changed)
}

fn problem_of(error: &ReleasePlanError) -> Option<VersionProblem> {
    match error {
        ReleasePlanError::Version(refused) => Some(refused.problem()),
        _ => None,
    }
}

/// The library refusal a plan was refused with.
fn library_error(error: ReleasePlanError) -> LibraryError {
    match error {
        ReleasePlanError::Library(error) => error,
        other => panic!("{other}"),
    }
}

// catches: a version the template has planned again, so a released version could be moved or
// replaced (REQ-010 §3).
#[test]
fn a_version_the_template_has_is_refused() {
    let library = coding_changed_since_2_0();

    let error = refused_plan(&library, "coding", "2.0");

    let existing = ReleasePlanError::AlreadyReleased {
        template: "coding".to_string(),
        version: version("2.0"),
    };
    assert_eq!(error, existing);
}

// catches: a version that differs from a released one only by case or a written zero planned,
// so two tags collide on a filesystem that ignores case, or an owner reads two versions as one.
#[test]
fn a_version_that_reads_as_one_the_template_has_is_refused() {
    let library = released_and_changed("2.1-a");

    let cases = ["2.1-A", "2.1.0-a", "2.1.0-A"];

    for case in cases {
        let reads_as = ReleasePlanError::ReadsAsReleased {
            template: "coding".to_string(),
            version: version(case),
            released: version("2.1-a"),
        };
        assert_eq!(refused_plan(&library, "coding", case), reads_as, "{case}");
    }
    for different in ["2.1-b", "2.1.1-a", "2.1"] {
        assert!(
            plan_on(&library, "coding", different).is_ok(),
            "{different}"
        );
    }
}

// catches: a version that differs from a released one only by a written zero planned, either
// way, so an owner reads two versions as one.
#[test]
fn a_version_that_differs_from_a_released_one_only_by_a_written_zero_is_refused() {
    let cases = [("2.0", "2.0.0"), ("2.1.0", "2.1")];

    for (released, case) in cases {
        let library = released_and_changed(released);
        let reads_as = ReleasePlanError::ReadsAsReleased {
            template: "coding".to_string(),
            version: version(case),
            released: version(released),
        };
        assert_eq!(refused_plan(&library, "coding", case), reads_as, "{case}");
    }
}

// catches: a version outside the grammar planned, and so made part of a tag name: a path, an
// `@`, an empty text, a second spelling of a number, a lock-file ending in another case.
#[test]
fn a_malformed_version_is_refused() {
    let library = coding_changed_since_2_0();

    let cases = [
        ("..", VersionProblem::NotNumbers),
        ("2.0/x", VersionProblem::ForbiddenCharacter),
        ("@", VersionProblem::ForbiddenCharacter),
        ("", VersionProblem::Empty),
        ("2.01", VersionProblem::LeadingZero),
        ("3.0-x.LOCK", VersionProblem::LockEnding),
    ];

    for (case, problem) in cases {
        let error = refused_plan(&library, "coding", case);
        assert_eq!(problem_of(&error), Some(problem), "{case:?}: {error}");
    }
}

// catches: a release with nothing changed since the latest version planned, so a second version
// names the same content (REQ-010 §3, A1.5).
#[test]
fn a_release_with_nothing_changed_since_the_latest_version_is_refused() {
    let content = MemoryStore::default().with_template("coding", "");
    let library = MemoryLibrary::new(content.clone())
        .with_release("coding", "2.0", 100)
        .with_commit(content);

    let error = refused_plan(&library, "coding", "2.1");

    let unchanged = ReleasePlanError::NothingChanged {
        template: "coding".to_string(),
        latest: version("2.0"),
    };
    assert_eq!(error, unchanged);
    assert!(error.to_string().contains("nothing to release"), "{error}");
}

// catches: a template released that later reads cannot flatten (a link to a version its
// template does not have).
#[test]
fn a_template_that_would_not_flatten_as_released_is_refused() {
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("ahead", "[[entry]]\nlink = \"coding@9.9\"\n");
    let library = MemoryLibrary::new(content);

    let ahead = refused_plan(&library, "ahead", "1.0");

    assert!(matches!(
        library_error(ahead),
        LibraryError::UnknownVersion { .. }
    ));
}

// catches: a template released under a name outside the canonical form.
#[test]
fn a_template_name_outside_the_canonical_form_is_refused() {
    let library = MemoryLibrary::new(MemoryStore::default().with_template("coding", ""));

    let outside = refused_plan(&library, "../coding", "1.0");

    assert!(matches!(
        library_error(outside),
        LibraryError::InvalidName { .. }
    ));
}

// catches: a release planned for a template the library does not hold.
#[test]
fn a_template_the_library_does_not_hold_is_refused() {
    let library = MemoryLibrary::new(MemoryStore::default().with_template("coding", ""));

    let missing = refused_plan(&library, "rust", "1.0");

    assert!(matches!(
        library_error(missing),
        LibraryError::UnknownTemplate { .. }
    ));
}
