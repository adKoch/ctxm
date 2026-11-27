//! A planned release stored after the library changed, and the store's own refusal of a name:
//! the plan's identifier is bound to the library's state, a tag never moves, and every refusal
//! leaves the library as it was (REQ-010 §3).

use super::release_support::{
    coding_changed_since_2_0, content_now, plan_on, refused_leaving_history,
};
use super::version_support::version;
use crate::library::{ReleaseError, WriteError};

// catches: a plan whose identifier does not follow the library's state (its commit, or the
// latest version a link is released as), so `--yes` stores a release nobody reviewed; and a
// plan from before a change of the library stored anyway.
#[test]
fn a_plan_made_before_the_library_changed_has_another_identifier_and_is_not_stored() {
    let planned = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let again = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let moved_on = coding_changed_since_2_0().with_commit(content_now());
    let base_tagged = coding_changed_since_2_0().with_release("base", "1.2", 300);

    let after_commit = plan_on(&moved_on, "coding", "3.0").unwrap();
    let after_tag = plan_on(&base_tagged, "coding", "3.0").unwrap();
    let stale = refused_leaving_history(&moved_on, planned.release());

    assert_eq!(again.id(), planned.id());
    assert_ne!(after_commit.id(), planned.id());
    assert_ne!(after_tag.id(), planned.id());
    assert!(matches!(
        stale,
        ReleaseError::Write(WriteError::Stale { .. })
    ));
}

// catches: a version tagged by hand between the plan and the write moved or replaced by the
// stored release (REQ-010 §3), which the library's identifier alone does not show.
#[test]
fn a_version_tagged_by_hand_after_the_plan_is_never_moved() {
    let planned = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let tagged = coding_changed_since_2_0().with_release("coding", "3.0", 300);

    let error = refused_leaving_history(&tagged, planned.release());

    let existing = ReleaseError::AlreadyReleased {
        template: "coding".to_string(),
        version: version("3.0"),
    };
    assert_eq!(error, existing);
}

// catches: a name the store cannot hold in a release refused as a generic write failure, without
// the template and the store's reason, or after part of the release was written.
#[test]
fn a_name_the_library_cannot_use_in_a_release_is_refused_naming_the_template_and_why() {
    let reason = "git refuses `~` in a tag name";
    let library = coding_changed_since_2_0().with_unusable_name("coding", reason);
    let planned = plan_on(&library, "coding", "3.0").unwrap();

    let error = refused_leaving_history(&library, planned.release());

    let unusable = ReleaseError::UnusableName {
        template: "coding".to_string(),
        version: version("3.0"),
        reason: reason.to_string(),
    };
    assert_eq!(error, unusable);
    let message = error.to_string();
    assert!(
        message.contains("`coding@3.0`") && message.contains(reason),
        "{message}"
    );
}
