//! The refusals of planning a release (REQ-010 §2.2, §3, A1.1, A1.5, D6): each sends the case
//! and expects its refusal, with the library as it was.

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
// template does not have), or a name outside the canonical form, or no template at all.
#[test]
fn a_template_that_cannot_be_released_as_it_is_is_refused() {
    let content = MemoryStore::default()
        .with_template("coding", "")
        .with_template("ahead", "[[entry]]\nlink = \"coding@9.9\"\n");
    let library = MemoryLibrary::new(content);

    let ahead = refused_plan(&library, "ahead", "1.0");
    let outside = refused_plan(&library, "../coding", "1.0");
    let missing = refused_plan(&library, "rust", "1.0");

    let library_error = |error| match error {
        ReleasePlanError::Library(error) => error,
        other => panic!("{other}"),
    };
    assert!(matches!(
        library_error(ahead),
        LibraryError::UnknownVersion { .. }
    ));
    assert!(matches!(
        library_error(outside),
        LibraryError::InvalidName { .. }
    ));
    assert!(matches!(
        library_error(missing),
        LibraryError::UnknownTemplate { .. }
    ));
}
