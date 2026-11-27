use ctxm_core::apply::{ChangeKind, CodeRisk, PlannedFile};
use ctxm_core::handler::{Warning, WarningKind};
use ctxm_core::history::{ManagedFile, TemplatePin};
use ctxm_core::MergeType;

use super::*;

fn plain() -> Style {
    Style::for_stream(false, false, false)
}

fn planned(change: ChangeKind) -> PlannedFile {
    PlannedFile {
        path: "CLAUDE.md".to_string(),
        change,
        merge_type: Some(MergeType::MarkdownMerge),
        before: None,
        content: Vec::new(),
        executable: false,
        risks: Vec::new(),
        warnings: Vec::new(),
    }
}

#[test]
fn a_file_line_names_the_change_the_path_and_the_merge_type() {
    let file = planned(ChangeKind::Modify);
    assert_eq!(
        file_lines(&file, plain()),
        ["modify     CLAUDE.md (markdown-merge)"]
    );
}

#[test]
fn an_executable_change_that_can_run_code_is_marked_under_its_line() {
    let file = PlannedFile {
        path: "run.sh".to_string(),
        merge_type: Some(MergeType::Replace),
        executable: true,
        risks: vec![CodeRisk::Executable, CodeRisk::Script],
        ..planned(ChangeKind::Create)
    };
    let lines = file_lines(&file, plain());
    assert_eq!(lines[0], "create     run.sh (replace, EXECUTABLE)");
    let mark = "           !! CAN RUN CODE: executable file; script (starts with #!)";
    assert_eq!(lines[1], mark);
}

#[test]
fn a_file_the_apply_leaves_as_it_is_carries_no_mark() {
    let file = PlannedFile {
        risks: vec![CodeRisk::Envrc],
        ..planned(ChangeKind::Unchanged)
    };
    assert_eq!(file_lines(&file, plain()).len(), 1);
}

#[test]
fn a_skipped_file_is_not_managed_and_shows_why() {
    let warning = Warning {
        target: "CLAUDE.md".to_string(),
        kind: WarningKind::SkippedExisting,
    };
    let file = PlannedFile {
        merge_type: None,
        warnings: vec![warning],
        ..planned(ChangeKind::Skip)
    };
    let lines = file_lines(&file, plain());
    assert_eq!(lines[0], "skip       CLAUDE.md (not managed)");
    assert_eq!(
        lines[1],
        "           warning: already exists, left unchanged"
    );
}

#[test]
fn a_hostile_path_is_escaped() {
    let file = PlannedFile {
        path: "a\u{1b}[2J\nb".to_string(),
        ..planned(ChangeKind::Create)
    };
    let line = summary(&file);
    assert_eq!(line, "create     a\\u{1b}[2J\\nb (markdown-merge)");
}

#[test]
fn the_mark_is_painted_on_a_terminal() {
    let file = PlannedFile {
        risks: vec![CodeRisk::Envrc],
        ..planned(ChangeKind::Create)
    };
    let painted = Style::for_stream(true, false, false);
    assert!(file_lines(&file, painted)[1].starts_with('\u{1b}'));
}

fn applied(name: &str) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c0ffee1".to_string()),
    }
}

fn history_with_file_of(template: &str) -> History {
    let file = ManagedFile {
        path: "CLAUDE.md".to_string(),
        templates: vec![template.to_string()],
        merge_type: MergeType::MarkdownMerge,
        executable: false,
        has_base: false,
        base_executable: None,
        conflicted: false,
    };
    History {
        files: vec![file],
        ..History::default()
    }
}

#[test]
fn nothing_is_managed_when_the_history_holds_no_file_of_the_template() {
    let rust = applied("rust");
    assert!(nothing_managed(&History::default(), &rust));
    assert!(nothing_managed(&history_with_file_of("other"), &rust));
    assert!(!nothing_managed(&history_with_file_of("rust"), &rust));
}
