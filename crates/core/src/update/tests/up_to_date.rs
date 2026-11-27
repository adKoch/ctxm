//! An update is up to date when it keeps the pin and the values and writes no file: the test
//! `ctxm update` and the API's `getIncoming` share (TSK-047).

use crate::library::Library;
use std::collections::BTreeMap;

use super::{applied_c1, builtins, edit, library_c1, library_c2, plan, MemoryProject, MemoryStore};
use crate::history::{load_history, History};
use crate::update::{plan_update, UpdatePlan, UpdateRequest};

/// Plans the update of `go` to commit `c1`, the pin the project already has.
fn plan_at_c1(library: &MemoryStore, project: &MemoryProject) -> UpdatePlan {
    let project_builtins = builtins();
    let request = UpdateRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values: &BTreeMap::new(),
        project: &project_builtins,
    };
    plan_update(Library::of(library), project, &request).unwrap()
}

fn history_of(project: &MemoryProject) -> History {
    load_history(project)
        .unwrap()
        .expect("the project has a lock")
}

#[test]
fn the_same_pin_with_nothing_to_write_is_up_to_date() {
    let project = applied_c1();

    let plan = plan_at_c1(&library_c1(), &project);

    assert!(plan.is_up_to_date(&history_of(&project)));
}

#[test]
fn a_local_edit_alone_keeps_the_update_up_to_date() {
    let mut project = applied_c1();
    edit(&mut project, "docs/language.md", "Written in go!\n");

    let plan = plan_at_c1(&library_c1(), &project);

    assert!(plan.is_up_to_date(&history_of(&project)));
}

#[test]
fn a_new_library_commit_is_not_up_to_date() {
    let project = applied_c1();

    let plan = plan(&library_c2(), &project);

    assert!(!plan.is_up_to_date(&history_of(&project)));
}
