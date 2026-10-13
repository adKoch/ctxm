//! The no-final-newline matrix (ours, base, theirs with and without) for every handler's `merge`,
//! in LF and in CRLF files: each marker a whole line ending in the file's line ending, each side's
//! text unchanged, and `resolve` still finding them.

use crate::handler::FormatHandler;
use crate::resolve::find_marker;
use crate::{MarkdownHandler, MergeOutcome, TextHandler, TomlHandler, WholeFileHandler};

const MARKERS: [&str; 4] = [
    "<<<<<<< ours",
    "||||||| original",
    "=======",
    ">>>>>>> theirs",
];
const CLOSING: usize = 3;
const BOM: char = '\u{feff}';

/// Base, ours and theirs, each ending in a line break, that conflict on their last line only.
type Sides = [&'static str; 3];

fn updates() -> Vec<(&'static dyn FormatHandler, Sides)> {
    vec![
        (&TextHandler, ["a\nc\n", "a\nb\n", "a\nd\n"]),
        (&TextHandler, ["\u{feff}a\nc\n", "\u{feff}a\nb\n", "a\nd\n"]),
        (&WholeFileHandler, ["a\nc\n", "a\nb\n", "a\nd\n"]),
        (&MarkdownHandler, ["## A\nc\n", "## A\nb\n", "## A\nd\n"]),
        (
            &MarkdownHandler,
            [
                "## A\nx\n\n## B\nc\n",
                "## A\nx\n\n## B\nb\n",
                "## A\nx\n\n## B\nd\n",
            ],
        ),
        (
            &MarkdownHandler,
            [
                "## A\nx\n## B\nc\n",
                "## A\nx\n## B\n",
                "## A\nx\n## B\nd\n",
            ],
        ),
        (&TomlHandler, ["a = 1\n", "a = 2\n", "a = 3\n"]),
        (
            &TomlHandler,
            ["x = 0\na = 1\n", "x = 0\na = 2\n", "x = 0\na = 3\n"],
        ),
        (&TomlHandler, ["[a]\nk = 1\n", "a = 2\n", "[a]\nk = 3\n"]),
    ]
}

#[test]
fn every_marker_is_a_whole_line_and_each_side_keeps_its_text() {
    for (handler, sides) in updates() {
        for line_end in ["\n", "\r\n"] {
            for cut in 0..8 {
                let [base, ours, theirs] = without_final_break(sides, line_end, cut);
                let row = format!("{} {base:?} {ours:?} {theirs:?}", handler.name());
                let MergeOutcome::Conflicted(marked) = handler.merge(&base, &ours, &theirs) else {
                    panic!("{row}: expected a conflict");
                };
                // The file's style is its first line break's; a file without one takes `\n`.
                let file_end = if ours.contains('\n') { line_end } else { "\n" };
                assert!(markers_end_in(&marked, file_end), "{row}: {marked:?}");
                assert!(find_marker(marked.as_bytes()).is_some(), "{row}");
                for (index, side) in [ours, base, theirs].iter().enumerate() {
                    // TOML's per-key block writes each side's key line itself, in the file's style.
                    let rewritten = side.replace("\r\n", "\n").replace('\n', file_end);
                    let kept = side_is_kept(&marked, index, side, file_end)
                        || handler.name() == "toml"
                            && side_is_kept(&marked, index, &rewritten, file_end);
                    assert!(kept, "{row}: {marked:?}");
                }
            }
        }
    }
}

/// The sides written with `line_end`; bit 0 cuts the base's final line break, bit 1 the ours',
/// bit 2 the theirs'.
fn without_final_break(sides: Sides, line_end: &str, cut: usize) -> [String; 3] {
    [0, 1, 2].map(|side| {
        let text = sides[side].replace('\n', line_end);
        match cut & (1 << side) {
            0 => text,
            _ => text.trim_end_matches(['\r', '\n']).to_owned(),
        }
    })
}

/// Every marker is a whole line ending in `line_end`, and no other line holds one.
fn markers_end_in(marked: &str, line_end: &str) -> bool {
    marked.split_inclusive('\n').all(|line| {
        let bare = line.trim_start_matches(BOM).trim_end_matches(['\r', '\n']);
        match MARKERS.contains(&bare) {
            true => line.trim_start_matches(BOM) == format!("{bare}{line_end}"),
            false => MARKERS.iter().all(|marker| !bare.contains(marker)),
        }
    })
}

/// The side, from the marked text without markers and the other sides' blocks; a `line_end`
/// before a marker may have been added (0 ours, 1 base, 2 theirs).
fn side_is_kept(marked: &str, index: usize, side: &str, line_end: &str) -> bool {
    let kept = keep_side(marked, index);
    let (kept, side) = (kept.trim_start_matches(BOM), side.trim_start_matches(BOM));
    kept == side || kept == format!("{side}{line_end}")
}

fn keep_side(marked: &str, keep: usize) -> String {
    let mut block = None;
    let mut kept = String::new();
    for line in marked.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\r', '\n']);
        match MARKERS.iter().position(|marker| *marker == bare) {
            Some(CLOSING) => block = None,
            Some(position) => block = Some(position),
            None if block.is_none_or(|side| side == keep) => kept.push_str(line),
            None => {}
        }
    }
    kept
}
