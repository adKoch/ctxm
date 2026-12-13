//! TSK-159: line marks for every merge type, combined straight onto a target: lines from two
//! templates, an override, the project's own layer and a file already there.

use crate::apply::attribution::LineMark;
use crate::apply::fragments::{Fragment, RenderedFragment};
use crate::apply::targets::{combine, Target};
use crate::history::ProjectFile;
use crate::library::{FlatEntry, ReadFrom, OWN_LAYER};
use crate::MergeType;

/// One fragment going to the target: who adds it, how, and its rendered text.
struct Piece<'a> {
    source: &'a str,
    merge_type: Option<MergeType>,
    text: &'a str,
}

fn piece<'a>(source: &'a str, merge_type: &str, text: &'a str) -> Piece<'a> {
    Piece {
        source,
        merge_type: Some(merge_type.parse().unwrap()),
        text,
    }
}

/// `pieces` combined onto `path`, which holds `before` (`None`: it does not exist yet).
fn combined(path: &str, before: Option<&str>, pieces: &[Piece]) -> Target {
    let fragments: Vec<RenderedFragment> = pieces.iter().map(|it| rendered(path, it)).collect();
    let before = before.map(|text| ProjectFile {
        bytes: text.as_bytes().to_vec(),
        executable: false,
    });
    let mut targets = combine(&|_| Ok(before.clone()), &fragments).unwrap();
    targets.remove(0)
}

fn rendered(path: &str, piece: &Piece) -> RenderedFragment {
    let entry = FlatEntry {
        fragment: format!("{}/fragment", piece.source),
        target: path.to_string(),
        merge_type: piece.merge_type,
        render: false,
        target_format: crate::library::TemplateFormat::V1,
        source: piece.source.to_string(),
        read_from: ReadFrom::Now,
    };
    let fragment = Fragment {
        entry,
        bytes: piece.text.as_bytes().to_vec(),
        executable: false,
    };
    let source = fragment.entry.source.clone();
    RenderedFragment {
        rendered: fragment.bytes.clone(),
        fragment,
        owner: source.clone(),
        mark: source,
    }
}

/// Each line of the target's content behind its mark: `A: line`, `existing: line`.
fn marked_lines(target: &Target) -> Vec<String> {
    let text = std::str::from_utf8(&target.content).unwrap();
    assert_eq!(
        text.lines().count(),
        target.marks.len(),
        "one mark per line"
    );
    let marks = target.marks.iter().map(|mark| match mark {
        LineMark::Existing => "existing",
        LineMark::Layer(source) => source,
    });
    let pairs = marks.zip(text.lines());
    pairs
        .map(|(mark, line)| format!("{mark}: {line}"))
        .collect()
}

#[test]
fn appended_text_lines_are_marked_by_template_after_the_files_own() {
    let pieces = [
        piece("a", "append", "from a\n"),
        piece("b", "prepend", "from b\n"),
    ];

    let target = combined("notes.txt", Some("mine"), &pieces);

    let expected = ["b: from b", "existing: mine", "a: from a"];
    assert_eq!(marked_lines(&target), expected);
}

#[test]
fn a_fragment_prepended_after_the_files_byte_order_mark_leaves_the_files_line_its_own() {
    let pieces = [piece("a", "prepend", "from a\n")];

    let target = combined("notes.txt", Some("\u{feff}mine\n"), &pieces);

    assert_eq!(
        marked_lines(&target),
        ["a: \u{feff}from a", "existing: mine"]
    );
}

#[test]
fn append_unique_marks_only_the_lines_it_adds() {
    let pieces = [piece("a", "append-unique", "x\ny\n")];

    let target = combined(".gitignore", Some("x\r\n"), &pieces);

    assert_eq!(marked_lines(&target), ["existing: x", "a: y"]);
}

#[test]
fn a_toml_override_marks_the_changed_key_and_keeps_the_rest() {
    let pieces = [
        piece("a", "toml-merge", "[tool]\nname = \"a\"\nlevel = 1\n"),
        piece("b", "toml-override", "[tool]\nlevel = 2\n"),
    ];

    let target = combined("ctxm.toml", Some("owner = 1\n"), &pieces);

    let expected = [
        "existing: owner = 1",
        "a: ",
        "a: [tool]",
        "a: name = \"a\"",
        "b: level = 2",
    ];
    assert_eq!(marked_lines(&target), expected);
}

#[test]
fn a_json_merge_marks_the_keys_each_template_adds() {
    let pieces = [
        piece("a", "json-merge", "{\n  \"a\": 1\n}\n"),
        piece("b", "json-merge", "{\n  \"b\": 2\n}\n"),
    ];

    let target = combined("settings.json", None, &pieces);

    let expected = ["a: {", "a:   \"a\": 1,", "b:   \"b\": 2", "a: }"];
    assert_eq!(marked_lines(&target), expected);
}

#[test]
fn the_own_layer_replacing_the_whole_file_marks_every_line_its_own() {
    let pieces = [
        piece("a", "markdown-merge", "# A\n\nKept by a.\n"),
        piece(OWN_LAYER, "replace", "# Mine\n\nKept by a.\n"),
    ];

    let target = combined("CLAUDE.md", Some("# Old\n"), &pieces);

    assert!(
        target.marks.iter().all(LineMark::is_own),
        "{:?}",
        target.marks
    );
    assert_eq!(target.marks.len(), 3);
}

#[test]
fn a_skipped_fragment_leaves_every_mark_as_it_was() {
    let pieces = [Piece {
        source: "a",
        merge_type: None,
        text: "theirs\n",
    }];

    let target = combined("notes.txt", Some("mine\nmore\n"), &pieces);

    assert_eq!(target.marks, vec![LineMark::Existing; 2]);
}
