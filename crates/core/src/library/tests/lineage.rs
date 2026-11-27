//! What a template inherits from (TSK-131, REQ-006): direct, indirect and forked-from sources,
//! and the problems that never stop the walk.

use super::memory_store::MemoryStore;
use crate::library::Library;
use crate::library::{lineage, Ancestor, AncestorKind, Lineage, Manifest};

pub(super) fn linking(names: &[&str]) -> String {
    let links = names
        .iter()
        .map(|name| format!("[[entry]]\nlink = \"{name}\"\n"));
    links.collect()
}

pub(super) fn lineage_of(store: &MemoryStore, name: &str, text: &str) -> Lineage {
    let manifest = Manifest::parse(name, text).unwrap();
    lineage(Library::of(store), name, &manifest).unwrap()
}

pub(super) fn ancestor(template: &str, kind: AncestorKind, in_library: bool) -> Ancestor {
    Ancestor {
        template: template.to_string(),
        kind,
        in_library,
    }
}

pub(super) fn via(template: &str) -> AncestorKind {
    AncestorKind::Indirect {
        via: template.to_string(),
    }
}

/// `game-code` → `agents-metawork` → `agents-base`.
pub(super) fn chain() -> MemoryStore {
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
