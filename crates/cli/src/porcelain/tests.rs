use std::collections::BTreeMap;

use ctxm_core::handler::Warning;
use ctxm_core::MergeType;

use super::*;

fn entry_with(merge_type: Option<MergeType>, render: bool) -> FlatEntry {
    FlatEntry {
        fragment: "rust/CLAUDE.md".to_string(),
        target: "CLAUDE.md".to_string(),
        merge_type,
        render,
        source: "rust".to_string(),
    }
}

#[test]
fn an_entry_line_has_five_tab_separated_fields() {
    let line = entry(&entry_with(Some(MergeType::MarkdownMerge), true));
    assert_eq!(
        line,
        "entry\trust/CLAUDE.md\tCLAUDE.md\tmarkdown-merge\trendered\trust"
    );
}

#[test]
fn an_entry_without_merge_type_says_default() {
    let line = entry(&entry_with(None, false));
    assert!(line.ends_with("\tdefault\tplain\trust"), "{line}");
}

#[test]
fn hostile_text_cannot_add_a_field_or_a_line() {
    assert_eq!(template("a\tb\nc"), "template\ta\\tb\\nc");
}

#[test]
fn show_lists_the_template_then_entries_then_variables() {
    let result = Flattened {
        template: "rust".to_string(),
        entries: vec![entry_with(None, false)],
        variables: BTreeMap::from([("lang".to_string(), "rust".to_string())]),
    };
    let lines = flattened(&result);
    assert_eq!(lines[0], "template\trust");
    assert!(lines[1].starts_with("entry\t"));
    assert_eq!(lines[2], "variable\tlang\trust");
}

fn planned(change: ChangeKind) -> PlannedFile {
    PlannedFile {
        path: "tools/run\t.sh".to_string(),
        change,
        merge_type: Some(MergeType::Replace),
        before: None,
        content: b"#!/bin/sh\n".to_vec(),
        executable: true,
        risks: vec![CodeRisk::Executable, CodeRisk::Script],
        warnings: Vec::new(),
    }
}

#[test]
fn a_change_record_has_path_change_merge_type_and_mode() {
    let line = change_record(&planned_facts(&planned(ChangeKind::Create)));
    assert_eq!(line, "change\ttools/run\\t.sh\tcreate\treplace\texecutable");
}

#[test]
fn a_skipped_file_has_no_merge_type() {
    let file = PlannedFile {
        merge_type: None,
        executable: false,
        ..planned(ChangeKind::Skip)
    };
    assert!(change_record(&planned_facts(&file)).ends_with("\tskip\tnone\tplain"));
}

#[test]
fn only_created_and_modified_files_are_marked() {
    assert_eq!(marks(&planned(ChangeKind::Modify)).len(), 2);
    assert!(marks(&planned(ChangeKind::Unchanged)).is_empty());
}

fn warned(kind: WarningKind) -> Vec<String> {
    let warning = Warning {
        target: "tools/run\t.sh".to_string(),
        kind,
    };
    let file = PlannedFile {
        warnings: vec![warning],
        ..planned(ChangeKind::Skip)
    };
    file_records(&file)
}

#[test]
fn a_warning_record_names_its_kind_with_a_fixed_word() {
    let records = warned(WarningKind::SkippedExisting);
    assert_eq!(records[1], "warning\ttools/run\\t.sh\texists");
    let records = warned(WarningKind::SkippedWithoutMergeType);
    assert_eq!(records[1], "warning\ttools/run\\t.sh\tno-merge-type");
}

#[test]
fn an_unreadable_input_names_the_input_and_the_problem() {
    let words = [
        (
            ContentSource::Existing,
            ContentProblem::InvalidToml,
            "existing-invalid-toml",
        ),
        (
            ContentSource::Existing,
            ContentProblem::NotUtf8Text,
            "existing-not-utf8",
        ),
        (
            ContentSource::Fragment,
            ContentProblem::InvalidToml,
            "fragment-invalid-toml",
        ),
        (
            ContentSource::Fragment,
            ContentProblem::NotUtf8Text,
            "fragment-not-utf8",
        ),
    ];
    for (source, problem, word) in words {
        let records = warned(WarningKind::Unreadable { source, problem });
        assert!(records[1].ends_with(&format!("\t{word}")), "{records:?}");
    }
}

fn updated(change: UpdateChange) -> UpdatedFile {
    UpdatedFile {
        path: "CLAUDE.md".to_string(),
        change,
        merge_type: Some(MergeType::MarkdownMerge),
        before: Some(b"old\n".to_vec()),
        content: None,
        executable: false,
        conflicted: true,
        risks: vec![CodeRisk::Envrc],
        warnings: Vec::new(),
    }
}

#[test]
fn a_conflicted_file_gets_a_conflict_record_after_its_change() {
    let records = updated_records(&updated(UpdateChange::Modify));
    assert_eq!(
        records[..2],
        [
            "change\tCLAUDE.md\tmodify\tmarkdown-merge\tplain",
            "conflict\tCLAUDE.md"
        ]
    );
}

#[test]
fn a_dropped_file_is_marked_and_a_kept_one_is_not() {
    let dropped = updated_records(&updated(UpdateChange::Drop));
    assert!(dropped[0].contains("\tdrop\t"), "{dropped:?}");
    let last = dropped.last().map(String::as_str);
    assert_eq!(last, Some("mark\tCLAUDE.md\tenvrc"));
    let kept = updated_records(&updated(UpdateChange::Keep));
    assert!(kept[0].contains("\tkeep\t"), "{kept:?}");
    assert!(
        kept.iter().all(|line| !line.starts_with("mark")),
        "{kept:?}"
    );
}

#[test]
fn a_resolved_record_escapes_the_path_and_counts_what_is_left() {
    assert_eq!(resolved("a\tb.md", 2), "resolved\ta\\tb.md\t2");
}
