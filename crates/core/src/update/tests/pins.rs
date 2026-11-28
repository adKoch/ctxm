//! An update moves each template to its latest version, one template alone, a version it names
//! (also an older one) or a commit (REQ-010 §2.6, A1.3, A1.4, h, j; D7/Q1 c), and reads every
//! template at the pin the plan records.

use super::pin_support::{only, pins, Pinned};
use super::{file, text};
use crate::history::TemplatePin;
use crate::library::tests::version_support::version;
use crate::update::{Downgrade, UpdateChange, UpdateScope, UpdateTo};

// catches: a 0.7 lock's first update that pins a template with a release to the library's
// commit, or one never released to anything but the current commit (D7/Q1 c).
#[test]
fn the_first_update_of_a_commit_lock_moves_released_templates_to_their_latest_version() {
    let library = Pinned::new();
    let project = library.applied();

    let plan = library.plan(&project, "a", UpdateScope::Every).unwrap();

    let current = TemplatePin::Commit(library.commits[2].clone());
    let released = library.release_pin("2.0", 1);
    let expected = [("a", &released), ("b", &current), ("c", &current)];
    assert_eq!(pins(plan.history()), expected);
}

// catches: the latest version read as the library is now, so a release changes with the
// library (REQ-010 §3); a never-released template read at anything but the current commit.
#[test]
fn a_template_moved_to_a_version_is_read_at_its_release() {
    let library = Pinned::new();
    let project = library.applied();

    let plan = library.plan(&project, "a", UpdateScope::Every).unwrap();

    assert_eq!(text(file(&plan, "a.txt").content.as_ref()), "a2");
    assert_eq!(text(file(&plan, "b.txt").content.as_ref()), "b3");
}

// catches: `update <template>` that moves the others too (REQ-010 §2.6).
#[test]
fn one_template_is_updated_alone() {
    let library = Pinned::new();
    let project = library.applied();

    let plan = library.plan(&project, "a", only(UpdateTo::Latest)).unwrap();

    let first = TemplatePin::Commit(library.commits[0].clone());
    let released = library.release_pin("2.0", 1);
    assert_eq!(
        pins(plan.history()),
        [("a", &released), ("b", &first), ("c", &first)]
    );
}

// catches: the templates left where they are read as the library is now, so updating one
// template changes the others (4A's inspection, nit 1).
#[test]
fn the_templates_left_are_read_at_their_own_pin() {
    let library = Pinned::new();
    let project = library.applied();

    let plan = library.plan(&project, "a", only(UpdateTo::Latest)).unwrap();

    assert_eq!(file(&plan, "b.txt").change, UpdateChange::Unchanged);
    assert_eq!(file(&plan, "c.txt").change, UpdateChange::Unchanged);
    assert_eq!(file(&plan, "a.txt").change, UpdateChange::Modify);
}

// catches: a named version that is ignored, or read as the latest.
#[test]
fn a_named_version_is_applied() {
    let library = Pinned::new();
    let project = library.applied();
    let to = only(UpdateTo::Version(version("1.0")));

    let plan = library.plan(&project, "a", to).unwrap();

    assert_eq!(
        plan.history().templates[0].pin,
        library.release_pin("1.0", 0)
    );
    assert!(plan.downgrades().is_empty());
}

// catches: an older version applied without the mark that asks the owner to look twice (h), or
// a newer one marked.
#[test]
fn an_older_version_is_marked_as_a_downgrade_and_a_newer_one_is_not() {
    let library = Pinned::new();
    let latest = library.updated(library.applied(), "a", only(UpdateTo::Latest));

    let older = library
        .plan(&latest, "a", only(UpdateTo::Version(version("1.0"))))
        .unwrap();
    let newer = library
        .plan(&latest, "a", only(UpdateTo::Version(version("2.0"))))
        .unwrap();

    let marked = Downgrade {
        template: "a".to_string(),
        from: version("2.0"),
        to: version("1.0"),
    };
    assert_eq!(older.downgrades(), [marked]);
    assert_eq!(text(file(&older, "a.txt").content.as_ref()), "a1");
    assert!(newer.downgrades().is_empty());
}

// catches: a move to a commit pin marked as a downgrade, which names no order.
#[test]
fn a_move_to_a_commit_names_no_downgrade() {
    let library = Pinned::new();
    let latest = library.updated(library.applied(), "a", only(UpdateTo::Latest));

    let plan = library
        .plan(&latest, "a", only(UpdateTo::Commit("c0de01".to_string())))
        .unwrap();

    assert!(plan.downgrades().is_empty());
}

// catches: a move from a commit pin to a version marked as a downgrade, which names no order,
// also when the commit is newer than the version's release.
#[test]
fn a_move_from_a_commit_names_no_downgrade() {
    let library = Pinned::new();
    let at_commit = only(UpdateTo::Commit("c0de03".to_string()));
    let newest = library.updated(library.applied(), "a", at_commit);

    let plan = library
        .plan(&newest, "a", only(UpdateTo::Version(version("1.0"))))
        .unwrap();

    assert_eq!(
        plan.history().templates[0].pin,
        library.release_pin("1.0", 0)
    );
    assert!(plan.downgrades().is_empty());
}

// catches: a commit named by an abbreviation recorded as it was written, not as its full id; a
// template moved to a commit and back to a version that stays on the commit.
#[test]
fn a_template_moves_to_a_commit_and_back_to_a_version() {
    let library = Pinned::new();
    let project = library.applied();

    let at_commit = library.updated(project, "a", only(UpdateTo::Commit("c0de02".to_string())));
    let pinned = library
        .plan(&at_commit, "a", only(UpdateTo::Latest))
        .unwrap();

    let history = crate::history::load_history(&at_commit).unwrap().unwrap();
    let commit = TemplatePin::Commit(library.commits[1].clone());
    assert_eq!(history.templates[0].pin, commit);
    assert_eq!(at_commit.text("a.txt").unwrap(), "a2");
    assert_eq!(
        pinned.history().templates[0].pin,
        library.release_pin("2.0", 1)
    );
}

// catches: an update that is not up to date once every template is where `update` puts it.
#[test]
fn an_update_twice_has_nothing_left_to_do() {
    let library = Pinned::new();
    let moved = library.updated(library.applied(), "a", UpdateScope::Every);

    let plan = library.plan(&moved, "a", UpdateScope::Every).unwrap();

    let before = crate::history::load_history(&moved).unwrap().unwrap();
    assert!(plan.is_up_to_date(&before));
}
