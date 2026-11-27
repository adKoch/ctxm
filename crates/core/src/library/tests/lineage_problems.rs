//! The problems a lineage reports without failing (TSK-131): a missing or unreadable linked
//! template, a refused link name and link cycles, found as flattening finds them.

use super::lineage::{ancestor, chain, lineage_of, linking, via};
use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{flatten, AncestorKind, LibraryError};

fn cycle(names: &[&str]) -> Option<LibraryError> {
    let path = names.iter().map(|name| name.to_string()).collect();
    Some(LibraryError::Cycle { path })
}

#[test]
fn a_missing_linked_template_is_listed_as_not_in_the_library_with_the_problem() {
    let found = lineage_of(&chain(), "game", &linking(&["nothing", "agents-base"]));

    assert_eq!(
        found.ancestors[0],
        ancestor("nothing", AncestorKind::Direct, false)
    );
    assert_eq!(found.ancestors.len(), 2);
    assert_eq!(
        found.problem.unwrap().to_string(),
        "template `game` links `nothing`, which does not exist"
    );
}

#[test]
fn a_cycle_back_to_the_asked_template_is_reported_and_the_walk_still_ends() {
    let store = MemoryStore::default()
        .with_template("b", &linking(&["c"]))
        .with_template("c", &linking(&["a", "b"]));

    let found = lineage_of(&store, "a", &linking(&["b"]));

    assert_eq!(
        found.ancestors,
        [
            ancestor("b", AncestorKind::Direct, true),
            ancestor("c", via("b"), true),
        ]
    );
    assert_eq!(found.problem, cycle(&["a", "b", "c", "a"]));
}

#[test]
fn a_cycle_between_two_templates_linked_directly_is_reported_as_flattening_reports_it() {
    let store = MemoryStore::default()
        .with_template("a", &linking(&["b", "c"]))
        .with_template("b", &linking(&["c"]))
        .with_template("c", &linking(&["b"]));

    let found = lineage_of(&store, "a", &linking(&["b", "c"]));

    assert_eq!(found.problem, cycle(&["b", "c", "b"]));
    assert_eq!(found.problem, flatten(Library::of(&store), "a").err());
    assert_eq!(found.ancestors.len(), 2);
}

#[test]
fn a_cycle_between_two_templates_reached_through_a_link_is_reported_as_flattening_reports_it() {
    let store = MemoryStore::default()
        .with_template("a", &linking(&["b"]))
        .with_template("b", &linking(&["c", "d"]))
        .with_template("c", &linking(&["d"]))
        .with_template("d", &linking(&["c"]));

    let found = lineage_of(&store, "a", &linking(&["b"]));

    assert_eq!(found.problem, cycle(&["c", "d", "c"]));
    assert_eq!(found.problem, flatten(Library::of(&store), "a").err());
    assert_eq!(
        found.ancestors,
        [
            ancestor("b", AncestorKind::Direct, true),
            ancestor("c", via("b"), true),
            ancestor("d", via("b"), true),
        ]
    );
}

#[test]
fn an_unreadable_linked_template_is_listed_and_its_problem_kept() {
    let store = MemoryStore::default().with_template("broken", "[[entry]]\nnope = 1\n");

    let found = lineage_of(&store, "game", &linking(&["broken"]));

    assert_eq!(
        found.ancestors,
        [ancestor("broken", AncestorKind::Direct, true)]
    );
    let problem = found.problem.unwrap().to_string();
    assert!(
        problem.starts_with("template `broken`: template.toml is invalid"),
        "{problem}"
    );
}

#[test]
fn a_link_name_the_library_cannot_hold_is_left_out_and_refused_as_flattening_refuses_it() {
    let found = lineage_of(&chain(), "game", &linking(&["agents-base", "../up"]));

    assert_eq!(
        found.ancestors,
        [ancestor("agents-base", AncestorKind::Direct, true)]
    );
    let problem = found.problem.unwrap().to_string();
    assert!(
        problem.starts_with("template `game`, entry 2 (link `../up`)"),
        "{problem}"
    );
}
