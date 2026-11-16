//! What a template inherits from (TSK-131, REQ-006): direct, indirect and forked-from sources,
//! and the problems that never stop the walk.

use super::memory_store::MemoryStore;
use crate::library::{lineage, Ancestor, AncestorKind, LibraryError, Lineage, Manifest};

fn linking(names: &[&str]) -> String {
    let links = names
        .iter()
        .map(|name| format!("[[entry]]\nlink = \"{name}\"\n"));
    links.collect()
}

fn lineage_of(store: &MemoryStore, name: &str, text: &str) -> Lineage {
    let manifest = Manifest::parse(name, text).unwrap();
    lineage(store, name, &manifest).unwrap()
}

fn ancestor(template: &str, kind: AncestorKind, in_library: bool) -> Ancestor {
    Ancestor {
        template: template.to_string(),
        kind,
        in_library,
    }
}

fn via(template: &str) -> AncestorKind {
    AncestorKind::Indirect {
        via: template.to_string(),
    }
}

/// `game-code` → `agents-metawork` → `agents-base`.
fn chain() -> MemoryStore {
    MemoryStore::default()
        .with_template("agents-base", "")
        .with_template("agents-metawork", &linking(&["agents-base"]))
}

#[test]
fn a_chain_lists_the_direct_link_then_the_one_reached_through_it() {
    let found = lineage_of(&chain(), "game-code", &linking(&["agents-metawork"]));

    assert_eq!(
        found.ancestors,
        [
            ancestor("agents-metawork", AncestorKind::Direct, true),
            ancestor("agents-base", via("agents-metawork"), true),
        ]
    );
    assert_eq!(found.problem, None);
}

#[test]
fn a_template_reached_directly_and_through_a_link_is_listed_once_as_direct() {
    let text = linking(&["agents-metawork", "agents-base"]);

    let found = lineage_of(&chain(), "game-code", &text);

    assert_eq!(
        found.ancestors,
        [
            ancestor("agents-metawork", AncestorKind::Direct, true),
            ancestor("agents-base", AncestorKind::Direct, true),
        ]
    );
}

#[test]
fn a_diamond_lists_the_shared_template_once_via_the_first_link_reaching_it() {
    let store = chain().with_template("agents-review", &linking(&["agents-base"]));
    let text = linking(&["agents-metawork", "agents-review"]);

    let found = lineage_of(&store, "game", &text);

    assert_eq!(
        found.ancestors[2],
        ancestor("agents-base", via("agents-metawork"), true)
    );
    assert_eq!(found.ancestors.len(), 3);
}

#[test]
fn forked_from_sources_say_their_commit_and_whether_the_library_still_holds_them() {
    let store = MemoryStore::default().with_template("art", "");
    let text = "[template]\nforked-from = [\"art@0123abc\", \"gone@4567def\", \"odd\"]\n";

    let found = lineage_of(&store, "copy", text);

    let forked = |commit: Option<&str>| AncestorKind::Forked {
        commit: commit.map(str::to_string),
    };
    assert_eq!(
        found.ancestors,
        [
            ancestor("art", forked(Some("0123abc")), true),
            ancestor("gone", forked(Some("4567def")), false),
            ancestor("odd", forked(None), false),
        ]
    );
}

#[test]
fn a_template_with_no_links_and_no_sources_has_an_empty_lineage() {
    let found = lineage_of(&MemoryStore::default(), "plain", "");

    assert_eq!(
        found,
        Lineage {
            ancestors: Vec::new(),
            problem: None
        }
    );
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
fn a_cycle_is_reported_and_the_walk_still_ends() {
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
    let path = ["a", "b", "c", "a"].map(str::to_string).to_vec();
    assert_eq!(found.problem, Some(LibraryError::Cycle { path }));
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
