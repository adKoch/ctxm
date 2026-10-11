//! The local diff of one file (TSK-030): unified, escaped, line by line.

use super::super::{Comparison, Current};
use super::local_diff;
use crate::history::ProjectError;

fn comparison(rendered: &str, current: Current) -> Comparison {
    Comparison {
        path: "CLAUDE.md".to_string(),
        rendered: rendered.as_bytes().to_vec(),
        current,
    }
}

fn on_disk(text: &str) -> Current {
    Current::Bytes(text.as_bytes().to_vec())
}

#[test]
fn an_unchanged_file_has_no_diff() {
    assert!(local_diff(&comparison("a\n", on_disk("a\n"))).is_empty());
}

#[test]
fn a_local_edit_is_a_unified_diff_from_rendered_to_current() {
    let diff = local_diff(&comparison("one\ntwo\n", on_disk("one\n2\n")));

    let expected = [
        "--- a/CLAUDE.md",
        "+++ b/CLAUDE.md",
        "@@ -1,2 +1,2 @@",
        " one",
        "-two",
        "+2",
    ];
    assert_eq!(diff, expected);
}

#[test]
fn a_missing_file_is_a_diff_to_dev_null() {
    let diff = local_diff(&comparison("one\n", Current::Missing));

    assert_eq!(
        diff,
        ["--- a/CLAUDE.md", "+++ /dev/null", "@@ -1 +0,0 @@", "-one"]
    );
}

#[test]
fn a_last_line_without_a_line_break_is_marked() {
    let diff = local_diff(&comparison("one\n", on_disk("one\ntwo")));

    assert_eq!(
        diff[diff.len() - 2..],
        ["+two", "\\ No newline at end of file"]
    );
}

#[test]
fn invisible_characters_are_escaped_and_lines_keep_their_structure() {
    let edited = "safe\u{202e}txt.exe\u{200b}\nx\ry\u{2028}z\n";

    let diff = local_diff(&comparison("safe\n", on_disk(edited)));

    let inserted: Vec<&String> = diff.iter().filter(|line| line.starts_with('+')).collect();
    assert_eq!(
        inserted,
        [
            "+++ b/CLAUDE.md",
            "+safe\\u{202e}txt.exe\\u{200b}",
            "+x\\u{d}y\\u{2028}z",
        ]
    );
}

#[test]
fn content_that_is_not_utf8_is_reported_as_binary() {
    let current = Current::Bytes(vec![0xff, 0xfe, 0x00]);

    let diff = local_diff(&comparison("text\n", current));

    assert_eq!(diff, ["Binary files a/CLAUDE.md and b/CLAUDE.md differ"]);
}

#[test]
fn an_unreadable_file_has_no_diff() {
    let refused = ProjectError::ThroughSymlink("CLAUDE.md".to_string());

    assert!(local_diff(&comparison("a\n", Current::Unreadable(refused))).is_empty());
}
