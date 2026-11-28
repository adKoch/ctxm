//! A store that fails while the clash warning looks for its remedy leaves the plan as it is: the
//! warning informs and never decides the write (main, 2026-11-28, answer 3).

use std::collections::BTreeMap;

use crate::library::tests::plan_clash_support::{builtins, library, opened, project_of, released};
use crate::update::{plan_scoped_update, ScopedUpdate, UpdateRequest, UpdateScope, UpdateTo};

// catches: a failing store, met only while the remedy is tried, that refuses the update, or
// that is passed over so the plan shows no clash and no word that it could not look.
#[test]
fn a_store_that_fails_in_the_remedy_trial_leaves_the_plan_and_says_the_clashes_were_not_read() {
    let mut library = library();
    library.past = library.past.with_lost_release("python", "1.3");
    let templates = vec![
        released(&library, "python", "1.0"),
        released(&library, "godot", "1.0"),
    ];
    let project = project_of(templates);
    let (values, project_builtins, commit) = (BTreeMap::new(), builtins(), opened(&library));
    let request = UpdateRequest {
        template: "godot",
        source: "local",
        commit: &commit,
        values: &values,
        project: &project_builtins,
    };
    let scope = UpdateScope::Only(UpdateTo::Latest);

    let plan = plan_scoped_update(
        library.library(),
        &project,
        &ScopedUpdate { request, scope },
    );

    let plan = plan.expect("the plan itself succeeds");
    assert_eq!(plan.clashes().groups(), []);
    assert!(plan.clashes().unread().is_some(), "{:?}", plan.clashes());
}
