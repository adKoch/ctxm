//! An apply carries the clash warning of the templates it reads (REQ-010 d): the project's first
//! template, which links two versions of one, and a template added beside another.

use std::collections::BTreeMap;

use crate::apply::{plan_applying_to, ApplyRequest, Applying, PinnedApply};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::plan_clash_support::{
    builtins, library, opened, project_of, read_groups, released,
};
use crate::library::tests::two_versions_support::{linking, TwoVersions};
use crate::update::UpdateTo;

fn applying(library: &TwoVersions, project: &MemoryProject, template: &str) -> Applying {
    let (values, project_builtins, commit) = (BTreeMap::new(), builtins(), opened(library));
    let request = ApplyRequest {
        template,
        source: "local",
        commit: &commit,
        values: &values,
        project: &project_builtins,
    };
    let pinned = PinnedApply {
        request,
        to: UpdateTo::Latest,
    };
    plan_applying_to(library.library(), project, &pinned).unwrap()
}

// catches: the first template's apply with no warning for two versions of one template that its
// own links read.
#[test]
fn the_first_template_warns_of_two_versions_it_links() {
    let both = linking(&["coding@2.0", "coding@3.0"]);
    let library = library()
        .with_template("both", &both)
        .with_release_of("both", &both, "1.0");

    let Applying::First(plan) = applying(&library, &MemoryProject::default(), "both") else {
        panic!("both is the project's first template");
    };

    let [group] = read_groups(plan.clashes()) else {
        panic!("one pair of pins: {:?}", plan.clashes())
    };
    assert_eq!(group.replaced, library.pin("coding", "2.0"));
    assert_eq!(group.used, library.pin("coding", "3.0"));
}

// catches: an added template whose warning leaves out the version of a template the project
// already reads at its pin.
#[test]
fn an_added_template_warns_of_the_version_beside_one_the_project_reads() {
    let library = library();
    let project = project_of(vec![released(&library, "python", "1.0")]);

    let Applying::Added(plan) = applying(&library, &project, "godot") else {
        panic!("godot is added");
    };

    let [group] = read_groups(plan.clashes()) else {
        panic!("one pair of pins: {:?}", plan.clashes())
    };
    assert_eq!(group.replaced, library.pin("coding", "2.0"));
    assert_eq!(group.used, library.pin("coding", "3.0"));
    let remedy = group.removed_by.as_ref().expect("a remedy");
    assert_eq!(remedy.release.to_string(), "python@1.1");
}
