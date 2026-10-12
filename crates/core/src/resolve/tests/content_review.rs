//! Scenarios of TSK-046: the review of a resolution with content carries the flag and the
//! code-running marks an apply gives, and an identifier held to every input.

use super::with_content::{written, FIXED};
use super::{conflicted_project, history, managed, MARKED};
use crate::apply::{risks_of, ChangeKind, CodeRisk};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{compose_save, load_history, ProjectFiles};
use crate::resolve::{plan_resolve, plan_resolve_with_content};

/// A project whose lock lists `path` as conflicted with the flag `executable`, and nothing on
/// disk (an update's modify/delete conflict).
fn deleted_file_project(path: &str, executable: bool) -> MemoryProject {
    let mut history = history();
    let mut file = managed(path, true);
    file.executable = executable;
    history.files.push(file);
    let mut project = MemoryProject::default();
    let lock_only = compose_save(&history, &[]).unwrap();
    project.write_all(&lock_only).unwrap();
    project
}

#[test]
fn a_missing_file_is_created_with_the_flag_the_lock_records() {
    let mut project = deleted_file_project("check.sh", true);
    let content = b"#!/bin/sh\ncargo test\n";

    let plan = plan_resolve_with_content(&project, "check.sh", content).unwrap();

    assert_eq!(plan.change(), ChangeKind::Create);
    assert!(plan.executable());
    assert_eq!(plan.risks(), [CodeRisk::Executable, CodeRisk::Script]);
    assert_eq!(plan.code_running_changes(), 1);
    project.write_all(plan.write_plan()).unwrap();
    assert!(project.is_executable("check.sh"));
    let history = load_history(&project).unwrap().unwrap();
    assert!(!history.file("check.sh").unwrap().conflicted);
}

#[test]
fn an_existing_file_keeps_its_own_flag() {
    let plain = deleted_file_project("check.sh", true).with_file("check.sh", "#!/bin/sh\n");
    let marked = written(conflicted_project(), "a.md", MARKED.as_bytes(), true);

    let script = plan_resolve_with_content(&plain, "check.sh", b"#!/bin/sh\nmake\n").unwrap();
    let text = plan_resolve_with_content(&marked, "a.md", FIXED).unwrap();

    assert!(!script.executable());
    assert_eq!(script.risks(), [CodeRisk::Script]);
    assert!(text.executable());
    assert_eq!(text.risks(), [CodeRisk::Executable]);
}

/// Paths whose content or flag can run code, and one that cannot.
#[test]
fn resolved_content_carries_the_marks_an_apply_gives() {
    let cases: [(&str, bool, &[u8], &[CodeRisk]); 5] = [
        ("run.sh", false, b"#!/bin/sh\n", &[CodeRisk::Script]),
        ("tool", true, b"binary\n", &[CodeRisk::Executable]),
        (".envrc", false, b"use nix\n", &[CodeRisk::Envrc]),
        (
            ".claude/settings.json",
            false,
            b"{}\n",
            &[CodeRisk::ClaudeSettings],
        ),
        ("notes.md", false, b"# Notes\n", &[]),
    ];
    for (path, executable, content, expected) in cases {
        let project = deleted_file_project(path, executable);

        let plan = plan_resolve_with_content(&project, path, content).unwrap();

        assert_eq!(plan.risks(), expected, "{path}");
        assert_eq!(plan.risks(), risks_of(path, content, executable), "{path}");
        let code_running = usize::from(!expected.is_empty());
        assert_eq!(plan.code_running_changes(), code_running, "{path}");
    }
}

#[test]
fn content_equal_to_the_disk_keeps_its_marks_but_counts_as_no_code_running_change() {
    let project = deleted_file_project("run.sh", false).with_file("run.sh", "#!/bin/sh\n");

    let plan = plan_resolve_with_content(&project, "run.sh", b"#!/bin/sh\n").unwrap();

    assert_eq!(plan.change(), ChangeKind::Unchanged);
    assert_eq!(plan.risks(), [CodeRisk::Script]);
    assert_eq!(plan.code_running_changes(), 0);
    assert!(plan_resolve(&project, "run.sh").unwrap().risks().is_empty());
}

#[test]
fn the_identifier_is_the_same_for_the_same_inputs() {
    let project = conflicted_project();

    let first = plan_resolve_with_content(&project, "a.md", FIXED).unwrap();
    let second = plan_resolve_with_content(&project, "a.md", FIXED).unwrap();

    assert_eq!(first.id(), second.id());
    assert_eq!(first.id().len(), 64);
    assert!(first.id().bytes().all(|byte| byte.is_ascii_hexdigit()));
}

fn id_of(files: &MemoryProject, content: &[u8]) -> String {
    let plan = plan_resolve_with_content(files, "a.md", content).unwrap();
    plan.id().to_string()
}

#[test]
fn the_identifier_changes_with_the_lock_the_file_on_disk_or_the_content() {
    let project = conflicted_project().with_file("a.md", "fixed\n");
    let reference = id_of(&project, FIXED);
    let mut other_lock = conflicted_project()
        .with_file("a.md", "fixed\n")
        .with_file("b.md", "ok\n");
    let resolved_b = plan_resolve(&other_lock, "b.md").unwrap();
    other_lock.write_all(resolved_b.write_plan()).unwrap();
    let edited = conflicted_project().with_file("a.md", "fixed again\n");
    let flagged = written(conflicted_project(), "a.md", b"fixed\n", true);

    let others = [
        id_of(&other_lock, FIXED),
        id_of(&edited, FIXED),
        id_of(&flagged, FIXED),
        id_of(&project, b"# Rules\nUse make.\n"),
        plan_resolve(&project, "a.md").unwrap().id().to_string(),
    ];

    for other in &others {
        assert_ne!(other, &reference);
    }
}
