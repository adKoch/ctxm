//! Two versions of one template side by side (REQ-010 §2.4a, g): two layers in link order, the
//! later one winning where both write an entry; one version reached twice stays one layer.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::two_versions_support::{linking, names, TwoVersions};
use super::versioned_links::lineage_of;
use crate::library::{clashes, flatten_list, AncestorKind, FlatEntry, Library, ReadFrom};

fn targets(entries: &[FlatEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.target.as_str()).collect()
}

fn read_from<'a>(entries: &'a [FlatEntry], target: &str) -> &'a ReadFrom {
    let found = entries.iter().find(|entry| entry.target == target);
    &found
        .unwrap_or_else(|| panic!("no entry for {target}"))
        .read_from
}

// catches: the second version of a template dropped as a diamond, so a project gets only the
// version its first template links (REQ-010 §2.4a).
#[test]
fn two_versions_of_one_template_are_both_read() {
    let library = TwoVersions::new();

    let flattened = flatten_list(library.library(), &names(&["python", "godot"])).unwrap();

    assert_eq!(
        targets(&flattened.entries),
        ["RULE.md", "OLD.md", "NEW.md", "EXTRA.md"]
    );
    assert_eq!(
        read_from(&flattened.entries, "OLD.md"),
        &library.coding_at("2.0")
    );
    assert_eq!(
        read_from(&flattened.entries, "NEW.md"),
        &library.coding_at("3.0")
    );
}

// catches: the earlier layer kept where two versions write the same entry, against "the later
// one wins".
#[test]
fn the_later_version_in_link_order_wins_the_entry_both_write() {
    let library = TwoVersions::new();

    let python_first = flatten_list(library.library(), &names(&["python", "godot"])).unwrap();
    let godot_first = flatten_list(library.library(), &names(&["godot", "python"])).unwrap();

    let used = |entries: &[FlatEntry]| read_from(entries, "RULE.md").clone();
    assert_eq!(used(&python_first.entries), library.coding_at("3.0"));
    assert_eq!(used(&godot_first.entries), library.coding_at("2.0"));
}

// catches: a template read without a version (a project's commit pin) and the same template at
// a version taken for one layer, so one of them is lost (REQ-010 g).
#[test]
fn a_version_and_the_template_read_without_one_are_two_layers() {
    let library = TwoVersions::new();

    let flattened = flatten_list(library.library(), &names(&["coding", "python"])).unwrap();

    assert!(targets(&flattened.entries).contains(&"NEW.md"));
    assert_eq!(read_from(&flattened.entries, "NEW.md"), &ReadFrom::Now);
    assert_eq!(
        read_from(&flattened.entries, "RULE.md"),
        &library.coding_at("2.0")
    );
}

// catches: two releases tagged on one commit read as two layers, though they read the same files.
#[test]
fn two_versions_released_at_one_commit_are_one_layer() {
    let content = MemoryStore::default()
        .with_template(
            "coding",
            "[[entry]]\nfragment = \"a.md\"\ntarget = \"A.md\"\n",
        )
        .with_template("pair", &linking(&["coding@1.0", "coding@1.0-b"]))
        .with_fragment("a.md");
    let past = MemoryLibrary::new(content.clone())
        .with_release("coding", "1.0", 100)
        .with_release("coding", "1.0-b", 200);
    let library = Library {
        store: &content,
        releases: &past,
    };

    let found = clashes(library, &names(&["pair"])).unwrap();

    assert_eq!(found, []);
}

// catches: the lineage walking each template once by name, so what only the second version
// links is missing, and a problem only flattening finds.
#[test]
fn the_lineage_walks_both_versions_as_flattening_does() {
    let library = TwoVersions::new().with_template("pair", &linking(&["python", "godot"]));

    let found = lineage_of(library.library(), "pair");

    let extra = found
        .ancestors
        .iter()
        .find(|ancestor| ancestor.template == "extra");
    let via = AncestorKind::Indirect {
        via: "coding".to_string(),
    };
    assert_eq!(extra.map(|ancestor| &ancestor.kind), Some(&via));
    assert_eq!(found.problem, None);
}
