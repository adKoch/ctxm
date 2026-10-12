use super::*;

fn plain() -> Style {
    Style::for_stream(false, false, false)
}

fn updated(change: UpdateChange) -> UpdatedFile {
    UpdatedFile {
        path: "CLAUDE.md".to_string(),
        change,
        merge_type: Some(MergeType::MarkdownMerge),
        before: Some(b"old\n".to_vec()),
        content: Some(b"new\n".to_vec()),
        executable: false,
        conflicted: false,
        risks: Vec::new(),
        warnings: Vec::new(),
    }
}

#[test]
fn a_conflicted_file_says_conflict_on_its_line() {
    let file = UpdatedFile {
        conflicted: true,
        ..updated(UpdateChange::Modify)
    };
    assert_eq!(
        file_lines(&file, plain()),
        ["modify     CLAUDE.md (markdown-merge, CONFLICT)"]
    );
}

#[test]
fn dropped_and_kept_files_say_what_happens_to_them() {
    let removed = UpdatedFile {
        content: None,
        ..updated(UpdateChange::Drop)
    };
    let restored = updated(UpdateChange::Drop);
    let kept = updated(UpdateChange::Keep);
    let lines = [removed, restored, kept].map(|file| file_lines(&file, plain()));
    assert_eq!(lines[0][0], "drop       CLAUDE.md (markdown-merge)");
    assert!(
        lines[0][1].ends_with("removed (ctxm created it)"),
        "{lines:?}"
    );
    assert!(lines[1][1].contains("restored"), "{lines:?}");
    assert_eq!(lines[2][0], "keep       CLAUDE.md (markdown-merge)");
    assert!(lines[2][1].contains("kept as it is"), "{lines:?}");
}

#[test]
fn a_restored_file_that_can_run_code_is_marked_and_a_kept_one_is_not() {
    let risky = |change| UpdatedFile {
        risks: vec![CodeRisk::Envrc],
        ..updated(change)
    };
    assert!(file_lines(&risky(UpdateChange::Drop), plain())[1].contains("!! CAN RUN CODE"));
    let kept = file_lines(&risky(UpdateChange::Keep), plain());
    assert!(kept.iter().all(|line| !line.contains("!!")), "{kept:?}");
}

#[test]
fn only_written_or_removed_files_have_a_diff() {
    let removed = UpdatedFile {
        content: None,
        ..updated(UpdateChange::Drop)
    };
    let sides = removed.diffed().expect("a diff");
    assert_eq!((sides.before, sides.after), (Some(&b"old\n"[..]), None));
    for change in [
        UpdateChange::Keep,
        UpdateChange::Unchanged,
        UpdateChange::Skip,
    ] {
        assert!(updated(change).diffed().is_none(), "{change:?}");
    }
}

#[test]
fn the_heading_names_both_commits_escaped() {
    let previous = AppliedTemplate {
        name: "ru\nst".to_string(),
        source: "local".to_string(),
        commit: "c1".to_string(),
    };
    let target = AppliedTemplate {
        commit: "c2".to_string(),
        ..previous.clone()
    };
    let pins = Pins {
        previous: &previous,
        target: &target,
    };
    assert_eq!(
        heading(&pins),
        "update template ru\\nst (commit c1 -> c2, source local)"
    );
}

#[test]
fn the_resolve_hint_says_it_for_one_file_and_them_for_several() {
    let one = Conflicts {
        line: "1 file left with conflicts: a.md.".to_string(),
        one: true,
    };
    assert!(resolve_hint(one).contains(" Edit it, then"));
    let two = Conflicts {
        line: "2 files left with conflicts: a.md, b.md.".to_string(),
        one: false,
    };
    assert!(resolve_hint(two).contains(" Edit them, then"));
}
