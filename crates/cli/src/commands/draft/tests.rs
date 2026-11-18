use std::path::{Path, PathBuf};

use ctxm_core::apply::LineMark;

use super::lines::{marked_lines, origins, MarkedLine, Origin};
use super::out::existing_part;

fn layer(source: &str) -> LineMark {
    LineMark::Layer(source.to_string())
}

#[test]
fn each_line_takes_its_mark_and_loses_its_line_break() {
    let marks = [layer("game-code"), layer("."), LineMark::Existing];

    let lines = marked_lines("# A\r\nmine\nold", &marks);

    let expected = [
        (1, Origin::Template("game-code"), "# A"),
        (2, Origin::Own, "mine"),
        (3, Origin::Existing, "old"),
    ];
    let expected = expected.map(|(number, origin, text)| MarkedLine {
        number,
        origin,
        text,
    });
    assert_eq!(lines, expected);
}

#[test]
fn a_line_the_marks_do_not_reach_counts_as_already_in_the_file() {
    let marks = [layer("nix")];

    let lines = marked_lines("a\nb\n", &marks);

    assert_eq!(lines[1].origin, Origin::Existing);
    assert_eq!(lines.len(), 2);
}

#[test]
fn the_origins_are_listed_once_in_the_order_they_first_occur() {
    let marks = [
        layer("nix"),
        LineMark::Existing,
        layer("."),
        layer("nix"),
        layer("game-code"),
    ];

    let found = origins(&marks);

    let expected = [
        Origin::Template("nix"),
        Origin::Existing,
        Origin::Own,
        Origin::Template("game-code"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_porcelain_source_is_the_name_the_locks_dot_or_empty() {
    let sources = [Origin::Template("nix"), Origin::Own, Origin::Existing].map(Origin::source);

    assert_eq!(sources, ["nix", ".", ""]);
}

#[test]
fn the_existing_part_of_a_new_folder_is_its_first_existing_parent() {
    let root = std::env::temp_dir();
    let folder = root.join("ctxm-draft-out-missing").join("result");

    let (existing, rest) = existing_part(&folder);

    assert_eq!(existing, root);
    assert_eq!(rest, PathBuf::from("ctxm-draft-out-missing/result"));
}

#[test]
fn a_parent_step_below_the_existing_folders_stops_the_search() {
    let folder = Path::new("/ctxm-draft-out-missing/../tmp/result");

    let (existing, _) = existing_part(folder);

    assert!(!existing.exists());
}
