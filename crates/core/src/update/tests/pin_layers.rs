//! A template pinned to a version is one layer with a link to that version (REQ-010 §2.4a, g):
//! both read the version's release, wherever the library is opened.

use super::pin_support::Pinned;
use crate::history::AppliedTemplate;
use crate::library::tests::version_support::version;
use crate::library::{LayerPin, ReadFrom};
use crate::update::pinned::listed_at;

// catches: a version pin released at the commit the library is opened at that is read as the
// library now, a layer with no commit, while a link to the same version reads its release: one
// version as two layers, and a false clash between them (4C inspection r1, proposal).
#[test]
fn a_version_pin_at_the_opened_commit_is_the_layer_a_link_to_it_reads() {
    let library = Pinned::new();
    let opened = &library.commits[1];
    let pinned = AppliedTemplate {
        name: "a".to_string(),
        source: "local".to_string(),
        pin: library.release_pin("2.0", 1),
    };

    let listed = listed_at(library.library(), &[pinned], opened).unwrap();

    let linked = ReadFrom::at_version(&library.library, "a", &version("2.0")).unwrap();
    assert_eq!(listed[0].from, linked);
    assert!(matches!(
        LayerPin::of("a", &listed[0].from),
        LayerPin::Version(_)
    ));
}
