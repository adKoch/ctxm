use super::ChangeSides;

fn diff(before: Option<&[u8]>, after: Option<&[u8]>) -> Vec<String> {
    let sides = ChangeSides {
        path: "docs/a b.md",
        before,
        after,
    };
    sides.diff()
}

#[test]
fn a_created_file_is_diffed_from_dev_null() {
    let lines = diff(None, Some(b"one\n"));
    assert_eq!(
        lines,
        [
            "--- /dev/null",
            "+++ b/docs/a b.md",
            "@@ -0,0 +1 @@",
            "+one"
        ]
    );
}

#[test]
fn a_modified_file_is_diffed_from_the_file_before() {
    let lines = diff(Some(b"one\n"), Some(b"one\ntwo\n"));
    assert_eq!(lines[..2], ["--- a/docs/a b.md", "+++ b/docs/a b.md"]);
    assert_eq!(lines.last().map(String::as_str), Some("+two"));
}

#[test]
fn a_removed_file_is_diffed_to_dev_null() {
    let lines = diff(Some(b"one\n"), None);
    assert_eq!(lines[..2], ["--- a/docs/a b.md", "+++ /dev/null"]);
}

#[test]
fn a_created_binary_file_names_dev_null_too() {
    assert_eq!(
        diff(None, Some(&[0xff, 0x00])),
        ["Binary files /dev/null and b/docs/a b.md differ"]
    );
}

#[test]
fn nothing_on_either_side_has_no_diff() {
    assert!(diff(None, None).is_empty());
}

#[test]
fn a_path_with_control_characters_cannot_forge_the_header() {
    let sides = ChangeSides {
        path: "a\nb",
        before: None,
        after: Some(b"x\n"),
    };
    assert_eq!(sides.diff()[..2], ["--- /dev/null", "+++ b/a\\nb"]);
}
