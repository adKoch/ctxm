use ctxm_core::history::TemplatePin;
use ctxm_core::unapply::OriginalFlag;

use super::*;

fn plain() -> Style {
    Style::for_stream(false, false, false)
}

fn unapplied(change: UnapplyChange) -> UnappliedFile {
    UnappliedFile {
        path: "check.sh".to_string(),
        change,
        merge_type: MergeType::Replace,
        before: Some(b"edited\n".to_vec()),
        executable_before: true,
        content: Some(b"original\n".to_vec()),
        executable: true,
        original_flag: OriginalFlag::Recorded(true),
        risks: vec![CodeRisk::Executable],
    }
}

fn pin() -> AppliedTemplate {
    AppliedTemplate {
        name: "rust".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c1".to_string()),
    }
}

#[test]
fn a_restored_file_that_can_run_code_is_marked() {
    let lines = file_lines(&unapplied(UnapplyChange::Restore), plain());
    assert_eq!(lines[0], "restore    check.sh (replace, EXECUTABLE)");
    assert!(lines[1].contains("!! CAN RUN CODE"), "{lines:?}");
}

#[test]
fn a_file_left_as_it_is_is_never_marked() {
    for change in [
        UnapplyChange::Unchanged,
        UnapplyChange::Keep(KeptReason::CreatedAndEdited),
    ] {
        let lines = file_lines(&unapplied(change), plain());
        assert!(!lines.iter().any(|line| line.contains("!!")), "{lines:?}");
    }
}

#[test]
fn a_kept_file_says_why_and_whether_its_original_stays() {
    let conflict = unapplied(UnapplyChange::Keep(KeptReason::Conflict));
    let edited = unapplied(UnapplyChange::Keep(KeptReason::CreatedAndEdited));
    assert_eq!(
        conflict.note().unwrap(),
        "kept as it is: your edits conflict with removing the template's part; its original \
         stays in .ctxm/"
    );
    assert!(edited.note().unwrap().ends_with("; no longer managed"));
    assert_eq!(unapplied(UnapplyChange::Restore).note(), None);
}

#[test]
fn a_removed_file_diffs_to_nothing_and_a_kept_one_has_no_diff() {
    let removed = UnappliedFile {
        content: None,
        ..unapplied(UnapplyChange::Remove)
    };
    let sides = removed.diffed().expect("a diff");
    assert_eq!(sides.after, None);
    assert!(unapplied(UnapplyChange::Keep(KeptReason::Deleted))
        .diffed()
        .is_none());
}

#[test]
fn the_heading_names_what_is_unapplied_escaped() {
    let template = heading(&Request::Everything, &[pin()]);
    let file = heading(&Request::File("a\tb.md".to_string()), &[pin()]);
    let original = heading(&Request::TakeOriginal("CLAUDE.md".to_string()), &[pin()]);
    assert_eq!(template, "unapply template rust (commit c1, source local)");
    assert_eq!(
        file,
        "unapply a\\tb.md (template rust, commit c1, source local)"
    );
    assert!(original.starts_with("take the original of CLAUDE.md, discarding your edits"));
}

#[test]
fn the_heading_of_every_template_names_them_with_their_pin() {
    let nix = AppliedTemplate {
        name: "nix".to_string(),
        ..pin()
    };
    let heading = heading(&Request::Everything, &[pin(), nix]);
    assert_eq!(
        heading,
        "unapply templates rust, nix (commit c1, source local)"
    );
}

#[test]
fn a_restore_that_removes_the_executable_bit_says_so() {
    let plain_after = || UnappliedFile {
        executable: false,
        ..unapplied(UnapplyChange::Restore)
    };
    let cleared = plain_after();
    let left_plain = UnappliedFile {
        executable_before: false,
        ..plain_after()
    };
    let lines = file_lines(&cleared, plain());
    assert_eq!(
        lines[0],
        "restore    check.sh (replace, EXECUTABLE BIT REMOVED)"
    );
    assert_eq!(
        file_lines(&left_plain, plain())[0],
        "restore    check.sh (replace)"
    );
}
