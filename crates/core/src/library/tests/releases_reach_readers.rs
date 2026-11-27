//! Every path that flattens a template is given the library with its releases (3K): through a
//! library that has releases each path plans what it plans through a store with none.

use std::collections::BTreeMap;

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::apply::{plan_apply, ApplyRequest};
use crate::draft::{plan_draft, Draft, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::library::{compose_copy, flatten, CopyRequest, Library};
use crate::rendering::ProjectBuiltins;
use crate::update::{plan_update, UpdateRequest};

const TEMPLATE: &str = "[[entry]]\nfragment = \"rule.md\"\ntarget = \"RULE.md\"\n";

fn content() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", TEMPLATE)
        .with_fragment_bytes("rule.md", b"Use go.\n")
}

fn released() -> MemoryLibrary {
    MemoryLibrary::new(content()).with_release("go", "1.0", 100)
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

fn apply_request<'a>(
    values: &'a BTreeMap<String, String>,
    project: &'a ProjectBuiltins,
) -> ApplyRequest<'a> {
    ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1",
        values,
        project,
    }
}

// catches: a path that plans differently, or no longer plans, once the library it is given has releases.
#[test]
fn flattening_through_a_library_with_releases_gives_what_a_store_without_gives() {
    let with = flatten(Library::of(&released()), "go").unwrap();

    assert_eq!(with, flatten(Library::of(&content()), "go").unwrap());
}

// catches: a path that plans differently, or no longer plans, once the library it is given has releases.
#[test]
fn applying_through_a_library_with_releases_plans_what_a_store_without_plans() {
    let (values, project) = (BTreeMap::new(), builtins());
    let request = apply_request(&values, &project);

    let with = plan_apply(
        Library::of(&released()),
        &MemoryProject::default(),
        &request,
    );

    let without = plan_apply(Library::of(&content()), &MemoryProject::default(), &request);
    assert_eq!(with.unwrap().id(), without.unwrap().id());
}

// catches: a path that plans differently, or no longer plans, once the library it is given has releases.
#[test]
fn updating_through_a_library_with_releases_plans_what_a_store_without_plans() {
    let (values, builtins) = (BTreeMap::new(), builtins());
    let mut project = MemoryProject::default();
    let first = plan_apply(
        Library::of(&content()),
        &project,
        &apply_request(&values, &builtins),
    );
    project.write_all(first.unwrap().write_plan()).unwrap();
    let request = UpdateRequest {
        template: "go",
        source: "local",
        commit: "c2",
        values: &values,
        project: &builtins,
    };

    let with = plan_update(Library::of(&released()), &project, &request);

    let without = plan_update(Library::of(&content()), &project, &request);
    assert_eq!(with.unwrap().id(), without.unwrap().id());
}

// catches: a path that plans differently, or no longer plans, once the library it is given has releases.
#[test]
fn planning_a_draft_through_a_library_with_releases_plans_what_a_store_without_plans() {
    let draft = Draft {
        templates: vec!["go".to_string()],
        values: BTreeMap::new(),
        commit: "c1".to_string(),
        own: Vec::new(),
    };
    let project_builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1",
        project: &project_builtins,
    };

    let with = plan_draft(
        Library::of(&released()),
        &MemoryProject::default(),
        &request,
    );

    let without = plan_draft(Library::of(&content()), &MemoryProject::default(), &request);
    assert_eq!(with.unwrap().plan().id(), without.unwrap().plan().id());
}

// catches: a path that plans differently, or no longer plans, once the library it is given has releases.
#[test]
fn copying_through_a_library_with_releases_plans_what_a_store_without_plans() {
    let request = CopyRequest {
        name: "go-copy".to_string(),
        sources: vec!["go".to_string()],
        commit: "c1".to_string(),
    };

    let with = compose_copy(Library::of(&released()), &request).unwrap();

    let without = compose_copy(Library::of(&content()), &request).unwrap();
    assert_eq!(with.manifest, without.manifest);
}
