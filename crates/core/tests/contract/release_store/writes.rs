//! `ReleaseWriter`: a release is stored whole and moves the library on, or nothing is stored.

use super::super::port::{
    NewRelease, ReleaseError, ReleaseWriter, TemplateName, Version, WriteError,
};
use super::super::Side;
use super::{coding_at, listed, ContractSide};

const WRITTEN: &str = "[template]\ndescription = \"as written\"\n";
const RELEASED: &str = "[template]\ndescription = \"as released\"\n";

/// A release of the template with the text `RELEASED`, planned on the library as it is.
fn planned(library: &Side, template: &str, version: &str) -> NewRelease {
    NewRelease {
        template: TemplateName::parse(template).expect("a template name"),
        version: Version::parse(version).expect("a version"),
        manifest: RELEASED.to_string(),
        read_at: library.commit(),
    }
}

/// The error of a release that must be refused, once it is checked that the refusal left
/// everything a write could change as it was.
fn refused_leaving_all(library: &Side, release: &NewRelease) -> ReleaseError {
    let before = library.kept();
    let error = library
        .store()
        .store_release(release)
        .expect_err("a refusal");
    assert_eq!(library.kept(), before, "after: {error}");
    error
}

// catches: a release answered otherwise than it is then listed (another commit or time), the
// released text missing from the release's commit, or the library left where it was read.
#[test]
fn a_stored_release_is_listed_as_answered_at_a_new_commit_holding_the_released_text() {
    let library = Side::holding_coding(WRITTEN);
    let release = planned(&library, "coding", "1.0");

    let stored = library.store().store_release(&release).expect("stored");

    assert_ne!(stored.commit, release.read_at);
    assert_eq!(library.commit(), stored.commit);
    assert_eq!(
        coding_at(&library, &stored.commit).as_deref(),
        Some(RELEASED)
    );
    assert_eq!(
        coding_at(&library, &release.read_at).as_deref(),
        Some(WRITTEN)
    );
    assert_eq!(listed(&library, "coding"), [stored]);
}

// catches: a release whose text equals the stored one leaving the library's identifier where
// it was, so a plan made before it is stored unrefused, reviewed against an older library.
#[test]
fn a_release_of_unchanged_text_still_makes_a_plan_from_before_it_stale() {
    let library = Side::holding_coding(RELEASED);
    let unchanged = planned(&library, "coding", "1.0");
    let planned_before = planned(&library, "coding", "1.1");

    let stored = library.store().store_release(&unchanged).expect("stored");

    let stale = WriteError::Stale {
        read_at: planned_before.read_at.clone(),
        current: stored.commit,
    };
    let refused = refused_leaving_all(&library, &planned_before);
    assert_eq!(refused, ReleaseError::Write(stale));
}

// catches: a version the template has stored again or moved to another commit, also when its
// release was made by hand, or refused after something was written.
#[test]
fn a_version_the_template_has_is_refused_and_nothing_changes() {
    let library = Side::holding_coding(WRITTEN).with_release("coding", "2.0", 100);

    let refused = refused_leaving_all(&library, &planned(&library, "coding", "2.0"));

    let already = ReleaseError::AlreadyReleased {
        template: "coding".to_string(),
        version: Version::parse("2.0").expect("a version"),
    };
    assert_eq!(refused, already);
}

// catches: a release of a name the library holds no template for stored as a release of
// nothing, or refused after something was written.
#[test]
fn a_release_of_no_template_of_the_library_is_refused_and_nothing_changes() {
    let library = Side::holding_coding(WRITTEN);

    let refused = refused_leaving_all(&library, &planned(&library, "ghost", "1.0"));

    let unknown = WriteError::UnknownTemplate("ghost".to_string());
    assert_eq!(refused, ReleaseError::Write(unknown));
}

// catches: a release planned on an older library stored on top of a change it never saw, or
// refused after something was written.
#[test]
fn a_release_planned_before_the_library_moved_on_is_refused_and_nothing_changes() {
    let before = Side::holding_coding(WRITTEN);
    let planned_before = planned(&before, "coding", "1.0");
    let library = before.with_commit("# edited since\n");

    let refused = refused_leaving_all(&library, &planned_before);

    let stale = WriteError::Stale {
        read_at: planned_before.read_at.clone(),
        current: library.commit(),
    };
    assert_eq!(refused, ReleaseError::Write(stale));
}
