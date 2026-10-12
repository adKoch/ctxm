use ctxm_core::apply::{ChangeKind, PlannedFile};
use ctxm_core::MergeType;

use super::*;

fn planned(change: ChangeKind, before: Option<&[u8]>, content: &[u8]) -> PlannedFile {
    PlannedFile {
        path: "docs/a b.md".to_string(),
        change,
        merge_type: Some(MergeType::Replace),
        before: before.map(<[u8]>::to_vec),
        content: content.to_vec(),
        executable: false,
        risks: Vec::new(),
        warnings: Vec::new(),
    }
}

#[test]
fn only_y_or_yes_agrees_and_d_asks_for_the_diff() {
    assert_eq!(answer(Some("y")), Answer::Yes);
    assert_eq!(answer(Some(" YES \r")), Answer::Yes);
    assert_eq!(answer(Some("d")), Answer::ShowDiff);
    for other in ["", "n", "no", "yy", "ja", "diff"] {
        assert_eq!(answer(Some(other)), Answer::No, "{other:?}");
    }
    assert_eq!(answer(None), Answer::No);
}

#[test]
fn a_created_file_is_diffed_from_dev_null() {
    let file = planned(ChangeKind::Create, None, b"one\n");
    let lines = file_diff(&file);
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
fn a_modified_file_is_diffed_from_what_is_on_disk_now() {
    let file = planned(ChangeKind::Modify, Some(b"one\n"), b"one\ntwo\n");
    let lines = file_diff(&file);
    assert_eq!(lines[..2], ["--- a/docs/a b.md", "+++ b/docs/a b.md"]);
    assert_eq!(lines.last().map(String::as_str), Some("+two"));
}

#[test]
fn a_created_binary_file_names_dev_null_too() {
    let file = planned(ChangeKind::Create, None, &[0xff, 0x00]);
    assert_eq!(
        file_diff(&file),
        ["Binary files /dev/null and b/docs/a b.md differ"]
    );
}

#[test]
fn unchanged_and_skipped_files_have_no_diff() {
    for change in [ChangeKind::Unchanged, ChangeKind::Skip] {
        let file = planned(change, Some(b"old\n"), b"new\n");
        assert!(file_diff(&file).is_empty(), "{change:?}");
    }
}

#[test]
fn a_path_with_control_characters_cannot_forge_the_header() {
    let mut file = planned(ChangeKind::Create, None, b"x\n");
    file.path = "a\nb".to_string();
    assert_eq!(file_diff(&file)[..2], ["--- /dev/null", "+++ b/a\\nb"]);
}
