//! The clashes grouped per pair of pins (main's decision, from 4B's inspection), as status and
//! every plan show them.

use super::two_versions_support::TwoVersions;
use crate::library::{group_clashes, Clash, ClashEntry, LayerPin};

fn clash(fragment: &str, replaced: &LayerPin, used: &LayerPin) -> Clash {
    Clash {
        template: "coding".to_string(),
        fragment: fragment.to_string(),
        target: fragment.to_uppercase(),
        used: used.clone(),
        replaced: replaced.clone(),
        removed_by: None,
    }
}

// catches: the warning printed once per entry, not once per pair of pins (main's decision, 4B).
#[test]
fn clashes_of_one_pair_of_pins_are_one_group_and_other_pairs_another() {
    let library = TwoVersions::new();
    let (two, three) = (library.pin("coding", "2.0"), library.pin("coding", "3.0"));
    let commit = LayerPin::Commit("abcd".to_string());

    let groups = group_clashes(vec![
        clash("a", &two, &three),
        clash("b", &two, &commit),
        clash("c", &two, &three),
    ]);

    let entries = |index: usize| -> Vec<String> {
        let each = |entry: &ClashEntry| entry.fragment.clone();
        groups[index].entries.iter().map(each).collect()
    };
    assert_eq!(
        (groups.len(), entries(0), entries(1)),
        (
            2,
            vec!["a".to_string(), "c".to_string()],
            vec!["b".to_string()]
        )
    );
}
