//! A template pinned to a version is one layer with a link to that version (REQ-010 §2.4a, g):
//! both read the version's release, wherever the library is opened.

use super::pin_support::Pinned;
use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::tests::version_support::version;
use crate::library::{LayerPin, Listed, ReadFrom};
use crate::update::pinned::{listed_at, listed_at_pins};

// catches: a version pin released at the commit the library is opened at that is read as the
// library now, a layer with no commit, while a link to the same version reads its release: one
// version as two layers, and a false clash between them (4C inspection r1, proposal).
#[test]
fn a_version_pin_at_the_opened_commit_is_the_layer_a_link_to_it_reads() {
    let library = Pinned::new();
    let pinned = AppliedTemplate {
        name: "a".to_string(),
        source: "local".to_string(),
        pin: library.release_pin("2.0", 1),
    };

    let opened = &library.commits[1];
    let listed = listed_at(library.library(), &[pinned], opened).unwrap();

    let linked = ReadFrom::at_version(&library.library, "a", &version("2.0")).unwrap();
    assert_eq!(listed[0].from, linked);
    assert!(matches!(
        LayerPin::of("a", &listed[0].from),
        LayerPin::Version(_)
    ));
}

fn pinned_to(name: &str, pin: TemplatePin) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin,
    }
}

fn commit_pin(commit: &str) -> TemplatePin {
    TemplatePin::Commit(commit.to_string())
}

// catches: a commit pin read as the library now (no commit) in the project's status, a layer
// with no commit, so a version released at that commit is a second layer: a false clash that
// the plans do not show (4G inspection r1, nit 9).
#[test]
fn a_commit_pin_is_the_layer_a_version_released_at_that_commit_reads() {
    let library = Pinned::new();
    let at_release = library.release_pin("2.0", 1);
    let released = listed_at_pins(library.library(), &[pinned_to("a", at_release)]).unwrap();
    let commit = LayerPin::of("a", &released[0].from)
        .commit()
        .unwrap()
        .to_string();

    let pinned = listed_at_pins(library.library(), &[pinned_to("a", commit_pin(&commit))]).unwrap();

    assert_eq!(pinned[0].from, ReadFrom::Commit(commit));
    // A layer is keyed by its template and the commit its pin reads (`LayerKey`).
    let layer_commit = |listed: &[Listed]| {
        LayerPin::of("a", &listed[0].from)
            .commit()
            .map(str::to_string)
    };
    assert_eq!(layer_commit(&pinned), layer_commit(&released));
}

// catches: a hand-edited abbreviated or upper-case commit pin read as a commit of its own, a
// second layer beside the full id the store holds (4G inspection r1, nit 9).
#[test]
fn an_abbreviated_or_upper_case_commit_pin_reads_as_the_full_lower_case_id() {
    let library = Pinned::new();
    let full = library.commits[0].clone();
    let written = [full[..8].to_string(), full.to_ascii_uppercase()];

    for text in written {
        let listed =
            listed_at_pins(library.library(), &[pinned_to("a", commit_pin(&text))]).unwrap();
        let held = listed_at(
            library.library(),
            &[pinned_to("a", commit_pin(&text))],
            &library.commits[2],
        )
        .unwrap();

        assert_eq!(listed[0].from, ReadFrom::Commit(full.clone()), "{text}");
        assert_eq!(held[0].from, listed[0].from, "{text}");
    }
}
