//! Plans carry the clash warning (REQ-010 d): of the templates the plan reads, from the pins it
//! flattened, grouped per pair of pins as status groups them; the identifier is not touched.

use std::collections::BTreeMap;

use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::plan_clash_support::{
    at_commit, builtins, library, opened, project_of, read_groups, released,
};
use crate::library::tests::two_versions_support::TwoVersions;
use crate::library::{ClashGroup, LayerPin, PlanClashes, Version};
use crate::update::{plan_scoped_update, ScopedUpdate, UpdateRequest, UpdateScope, UpdateTo};

/// The groups of the update of `template` by `scope`, the library opened at its latest commit.
fn clashes_of(
    library: &TwoVersions,
    project: &MemoryProject,
    (template, scope): (&str, UpdateScope),
) -> Vec<ClashGroup> {
    let (values, project_builtins, commit) = (BTreeMap::new(), builtins(), opened(library));
    let request = UpdateRequest {
        template,
        source: "local",
        commit: &commit,
        values: &values,
        project: &project_builtins,
    };
    let scoped = ScopedUpdate::plain(request, scope);
    let plan = plan_scoped_update(library.library(), project, &scoped).unwrap();
    read_groups(plan.clashes()).to_vec()
}

fn only_pair(groups: &[ClashGroup], library: &TwoVersions) {
    let [group] = groups else {
        panic!("one pair of pins: {groups:?}")
    };
    assert_eq!(group.template, "coding");
    assert_eq!(group.replaced, library.pin("coding", "2.0"));
    assert_eq!(group.used, library.pin("coding", "3.0"));
    assert_eq!(group.entries.len(), 1);
}

// catches: an update of every template that leaves out the warning for the two versions of
// `coding` its templates read (REQ-010 d).
#[test]
fn an_update_of_every_template_warns_of_the_two_versions_it_reads() {
    let library = library();
    let templates = vec![
        released(&library, "python", "1.0"),
        released(&library, "godot", "1.0"),
    ];
    let groups = clashes_of(
        &library,
        &project_of(templates),
        ("python", UpdateScope::Every),
    );
    only_pair(&groups, &library);
}

// catches: the remedy lost from a plan's warning: a release of `python` that links the newer
// `coding` only, as status names it.
#[test]
fn an_update_of_one_template_names_the_release_that_removes_the_clash() {
    let library = library();
    let templates = vec![
        released(&library, "python", "1.0"),
        released(&library, "godot", "1.0"),
    ];
    let scope = UpdateScope::Only(UpdateTo::Latest);
    let groups = clashes_of(&library, &project_of(templates), ("godot", scope));
    only_pair(&groups, &library);
    let remedy = groups[0].removed_by.as_ref().expect("a remedy");
    assert_eq!(remedy.release.to_string(), "python@1.1");
    assert_eq!(remedy.links.to_string(), "coding@3.0");
}

// catches: the warning found from the pins before the move: `python@1.1` links `coding@3.0` as
// `godot` does, so the clash `python@1.0` brings beside `godot` goes unwarned.
#[test]
fn an_update_to_a_named_version_warns_of_the_pins_after_the_move() {
    let library = library();
    let templates = vec![
        released(&library, "python", "1.1"),
        released(&library, "godot", "1.0"),
    ];
    let to = UpdateTo::Version(Version::parse("1.0").unwrap());
    let scope = UpdateScope::Only(to);
    let groups = clashes_of(&library, &project_of(templates), ("python", scope));
    only_pair(&groups, &library);
}

// catches: a template moved to a named commit whose warning is found from its pin before the
// move: `python@1.1` links `coding@3.0`, so the clash of `python` at that commit goes unwarned.
#[test]
fn an_update_to_a_named_commit_warns_of_the_template_as_read_at_that_commit() {
    let library = library();
    let templates = vec![
        released(&library, "python", "1.1"),
        released(&library, "godot", "1.0"),
    ];
    let to = UpdateTo::Commit(library.release("python", "1.0").commit);
    let scope = UpdateScope::Only(to);
    let groups = clashes_of(&library, &project_of(templates), ("python", scope));
    only_pair(&groups, &library);
}

// catches: a commit pin at the opened commit named as `now`, a layer no pin of a project records
// (A1.4), in a clash with a version of the same template.
#[test]
fn a_commit_pin_at_the_opened_commit_is_named_as_that_commit() {
    let library = library();
    let commit = opened(&library);
    let templates = vec![
        at_commit("coding", &commit),
        released(&library, "python", "1.0"),
    ];
    let scope = UpdateScope::Only(UpdateTo::Latest);
    let groups = clashes_of(&library, &project_of(templates), ("python", scope));
    let [group] = groups.as_slice() else {
        panic!("one pair of pins: {groups:?}")
    };
    assert_eq!(group.replaced, LayerPin::Commit(commit.clone()));
    assert_eq!(group.used, library.pin("coding", "2.0"));
    assert!(group.headline().contains(&format!("at commit `{commit}`")));
}

// catches: a commit pin at the opened commit read as `now` beside a link to a version released
// at that commit, two layers of one state, so a false clash shows in the plan (4J report 1,
// the known limit).
#[test]
fn a_commit_pin_at_the_opened_commit_and_a_link_to_a_version_released_there_do_not_clash() {
    let library = library();
    let commit = library.release("coding", "3.0").commit;
    let templates = vec![
        at_commit("coding", &commit),
        released(&library, "godot", "1.0"),
    ];
    let request_commit = commit.clone();
    let (values, project_builtins) = (BTreeMap::new(), builtins());
    let request = UpdateRequest {
        template: "godot",
        source: "local",
        commit: &request_commit,
        values: &values,
        project: &project_builtins,
    };
    let scope = UpdateScope::Only(UpdateTo::Latest);
    let scoped = ScopedUpdate::plain(request, scope);
    let project = project_of(templates);
    let plan = plan_scoped_update(library.library(), &project, &scoped).unwrap();
    assert_eq!(plan.clashes(), &PlanClashes::Read(Vec::new()));
}
