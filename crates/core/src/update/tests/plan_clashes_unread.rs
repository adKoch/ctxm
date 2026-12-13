//! A store that fails while the clash warning looks for its remedy leaves the plan as it is: the
//! warning informs and never decides the write (main, on the owner's delegation of 0.8's
//! decisions: `ctxm/plans/v0.8.md`, "Main's answers (2026-11-28)", answer 3).

use std::collections::BTreeMap;

use crate::history::tests::plan_clash_support::{builtins, library, opened, project_of, released};
use crate::library::tests::two_versions_support::TwoVersions;
use crate::library::PlanClashes;
use crate::update::{
    plan_scoped_update, ScopedUpdate, UpdatePlan, UpdateRequest, UpdateScope, UpdateTo,
};

/// The update of `godot` to its latest, `python@1.0` beside it, the two clashing.
fn plan_on(library: &TwoVersions) -> UpdatePlan {
    let project = project_of(vec![
        released(library, "python", "1.0"),
        released(library, "godot", "1.0"),
    ]);
    let (values, project_builtins, commit) = (BTreeMap::new(), builtins(), opened(library));
    let request = UpdateRequest {
        template: "godot",
        source: "local",
        commit: &commit,
        values: &values,
        project: &project_builtins,
    };
    let scope = UpdateScope::Only(UpdateTo::Latest);
    let scoped = ScopedUpdate::plain(request, scope);
    plan_scoped_update(library.library(), &project, &scoped).expect("the plan itself succeeds")
}

// catches: a failing store, met only while the remedy is tried, that refuses the update, or
// that is passed over so the plan shows no clash and no word that it could not look.
#[test]
fn a_store_that_fails_in_the_remedy_trial_leaves_the_plan_and_says_the_clashes_were_not_read() {
    let mut library = library();
    library.past = library.past.with_lost_release("python", "1.3");

    let plan = plan_on(&library);

    assert!(
        matches!(plan.clashes(), PlanClashes::Unread(_)),
        "{:?}",
        plan.clashes()
    );
}

// catches: a failing remedy trial that changes the plan it informs: its identifier, its files,
// the history it records or its write plan differ from the same plan on a healthy store.
#[test]
fn a_store_that_fails_in_the_remedy_trial_leaves_the_plan_as_on_a_healthy_store() {
    let healthy = plan_on(&library());
    let mut failing = library();
    failing.past = failing.past.with_lost_release("python", "1.3");

    let plan = plan_on(&failing);

    assert_eq!(plan.id(), healthy.id());
    assert_eq!(plan.files(), healthy.files());
    assert_eq!(plan.history(), healthy.history());
    assert_eq!(plan.write_plan(), healthy.write_plan());
}
