//! A planned release stored after the library changed, and the store's own refusal of a name:
//! the plan's identifier is bound to the library's state, a tag never moves, and every refusal
//! leaves the library as it was (REQ-010 §3).

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::{
    coding_changed_since_2_0, content_now, plan_on, refused_leaving_history,
};
use super::version_support::version;
use crate::library::{NameRefusal, ReleaseError, WriteError};

/// `coding` released at 2.0 at that second, then changed.
fn released_at_second(second: i64) -> MemoryLibrary {
    let changed =
        MemoryStore::default().with_template("coding", "[template]\ndescription = \"x\"\n");
    MemoryLibrary::new(MemoryStore::default().with_template("coding", ""))
        .with_release("coding", "2.0", second)
        .with_commit(changed)
}

// catches: a plan whose identifier does not follow the library's state (its commit, or the
// latest version a link is released as), so `--yes` stores a release nobody reviewed.
#[test]
fn a_plan_made_again_after_the_library_changed_has_another_identifier() {
    let planned = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let again = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let moved_on = coding_changed_since_2_0().with_commit(content_now());
    let base_tagged = coding_changed_since_2_0().with_release("base", "1.2", 300);

    let after_commit = plan_on(&moved_on, "coding", "3.0").unwrap();
    let after_tag = plan_on(&base_tagged, "coding", "3.0").unwrap();

    assert_eq!(again.id(), planned.id());
    assert_ne!(after_commit.id(), planned.id());
    assert_ne!(after_tag.id(), planned.id());
}

// catches: a plan from before a change of the library stored anyway.
#[test]
fn a_plan_made_before_the_library_changed_is_not_stored() {
    let planned = plan_on(&coding_changed_since_2_0(), "coding", "3.0").unwrap();
    let moved_on = coding_changed_since_2_0().with_commit(content_now());

    let stale = refused_leaving_history(&moved_on, planned.release());

    assert!(matches!(
        stale,
        ReleaseError::Write(WriteError::Stale { .. })
    ));
}

// catches: an identifier that leaves out the latest version's release time, which the plan
// hands out with `since()`, so a re-tag that changes only the time keeps the identifier.
#[test]
fn a_latest_version_tagged_again_at_another_time_gives_another_identifier() {
    let planned = plan_on(&released_at_second(100), "coding", "3.0").unwrap();
    let retagged = plan_on(&released_at_second(150), "coding", "3.0").unwrap();

    assert_eq!(
        retagged.since().unwrap().commit,
        planned.since().unwrap().commit
    );
    assert_ne!(retagged.id(), planned.id());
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
    let reason = NameRefusal::BesideRelease {
        template: "coding@3.0/more".to_string(),
        version: version("1.0"),
    };
    let library = coding_changed_since_2_0().with_unusable_name("coding", reason.clone());
    let planned = plan_on(&library, "coding", "3.0").unwrap();

    let error = refused_leaving_history(&library, planned.release());

    let unusable = ReleaseError::UnusableName {
        template: "coding".to_string(),
        version: version("3.0"),
        reason: Box::new(reason),
    };
    assert_eq!(error, unusable);
    let message = error.to_string();
    assert!(
        message.contains("`coding@3.0`") && message.contains("`coding@3.0/more@1.0`"),
        "{message}"
    );
}
