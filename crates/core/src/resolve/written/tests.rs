//! `RESOLUTION_CHANGES` against `change_of`: the list the API's words are compared with holds
//! the changes a resolution can make, and no other.

use std::collections::BTreeSet;

use super::*;

/// What `change_of` answers for each shape of its inputs: the file missing or on disk, and no
/// content, the file's own content or other content.
fn changes_of_every_shape() -> BTreeSet<&'static str> {
    let on_disk = ProjectFile {
        bytes: b"as it is".to_vec(),
        executable: false,
    };
    let contents: [Option<&[u8]>; 3] = [None, Some(b"as it is"), Some(b"rewritten")];
    let shapes = [None, Some(&on_disk)]
        .into_iter()
        .flat_map(|before| contents.map(|content| (before, content)));
    shapes
        .map(|(before, content)| change_of(before, content).name())
        .collect()
}

// catches: a resolution given a change the list lacks (`skip`, or a new kind), or a change listed
// that no resolution makes, so the contract's `ResolutionReview.change` is compared with other
// words than a resolution's reply can carry.
#[test]
fn the_listed_changes_are_the_ones_a_resolution_makes() {
    let listed: BTreeSet<&str> = RESOLUTION_CHANGES
        .map(ChangeKind::name)
        .into_iter()
        .collect();

    assert_eq!(changes_of_every_shape(), listed);
}
