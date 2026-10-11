//! `ctxm diff` (TSK-030): local changes of managed files as a unified diff. The history is built
//! through the core, as no `apply` command exists yet.

#[path = "cli_support.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use ctxm_core::history::{
    compose_save, AppliedFile, AppliedTemplate, BaseCopy, FileAction, History, ManagedFile,
};
use ctxm_core::MergeType;
use support::{exit_code, stderr_of, stdout_of, Sandbox};

const PATHS: [&str; 2] = ["CLAUDE.md", "notes.md"];

/// A sandbox whose `project/` holds `CLAUDE.md` and `notes.md` as ctxm wrote them: "one\ntwo\n".
fn managed_project() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    let plan = compose_save(&history(), &applied()).expect("a valid history");
    for change in plan.changes() {
        if let FileAction::Write { bytes, .. } = &change.action {
            let path = project.join(&change.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    (sandbox, project)
}

fn history() -> History {
    let managed = |path: &&str| ManagedFile {
        path: path.to_string(),
        template: "rust".to_string(),
        merge_type: MergeType::Replace,
        executable: false,
        has_base: false,
    };
    History {
        templates: vec![AppliedTemplate {
            name: "rust".to_string(),
            source: "local".to_string(),
            commit: "c0ffee1".to_string(),
        }],
        values: Default::default(),
        files: PATHS.iter().map(managed).collect(),
    }
}

fn applied() -> Vec<AppliedFile> {
    let file = |path: &&str| AppliedFile {
        path: path.to_string(),
        merged: b"one\ntwo\n".to_vec(),
        base: BaseCopy::None,
        rendered: b"one\ntwo\n".to_vec(),
    };
    PATHS.iter().map(file).collect()
}

/// Runs `ctxm -C <project> <arguments>`.
fn run_in(sandbox: &Sandbox, project: &Path, arguments: &[&str]) -> Output {
    let project = project.to_str().expect("a UTF-8 path");
    let mut all = vec!["-C", project];
    all.extend_from_slice(arguments);
    sandbox.run(&all)
}

const CLAUDE_DIFF: &str = "--- a/CLAUDE.md\n+++ b/CLAUDE.md\n@@ -1,2 +1,2 @@\n one\n-two\n+mine\n";

#[test]
fn diff_prints_the_local_changes_of_every_changed_file_and_nothing_else() {
    let (sandbox, project) = managed_project();
    fs::write(project.join("CLAUDE.md"), "one\nmine\n").unwrap();

    for arguments in [&["diff"][..], &["diff", "--local"], &["diff", "CLAUDE.md"]] {
        let output = run_in(&sandbox, &project, arguments);

        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
        assert_eq!(stdout_of(&output), CLAUDE_DIFF, "{arguments:?}");
    }
}

#[test]
fn an_unchanged_file_asked_for_by_name_prints_nothing() {
    let (sandbox, project) = managed_project();
    fs::write(project.join("CLAUDE.md"), "one\nmine\n").unwrap();

    let output = run_in(&sandbox, &project, &["diff", "notes.md"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(stdout_of(&output).is_empty());
}

#[test]
fn a_deleted_file_is_a_diff_to_dev_null() {
    let (sandbox, project) = managed_project();
    fs::remove_file(project.join("notes.md")).unwrap();

    let output = run_in(&sandbox, &project, &["--porcelain", "diff"]);

    let expected = "--- a/notes.md\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-one\n-two\n";
    assert_eq!(stdout_of(&output), expected);
}

#[test]
fn invisible_characters_in_an_edit_are_escaped_and_lines_keep_their_structure() {
    let (sandbox, project) = managed_project();
    fs::write(
        project.join("CLAUDE.md"),
        "one\nrun \u{202e}gpj.exe\u{200b}\n",
    )
    .unwrap();

    let output = run_in(&sandbox, &project, &["diff"]);

    let printed = stdout_of(&output);
    let lines: Vec<&str> = printed.lines().collect();
    let expected = [
        "--- a/CLAUDE.md",
        "+++ b/CLAUDE.md",
        "@@ -1,2 +1,2 @@",
        " one",
        "-two",
        "+run \\u{202e}gpj.exe\\u{200b}",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn a_folder_without_a_history_is_not_managed() {
    let sandbox = Sandbox::with_empty_home();

    let output = sandbox.run(&["diff"]);

    assert_eq!(exit_code(&output), 1);
    assert!(stderr_of(&output).contains("is not managed by ctxm"));
}

#[test]
fn incoming_changes_are_refused_until_update_exists() {
    let (sandbox, project) = managed_project();

    let output = run_in(&sandbox, &project, &["diff", "--incoming"]);

    assert_eq!(exit_code(&output), 1);
    assert!(
        stderr_of(&output).contains("`ctxm update`"),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn a_file_ctxm_does_not_manage_is_refused() {
    let (sandbox, project) = managed_project();

    let output = run_in(&sandbox, &project, &["diff", "README.md"]);

    assert_eq!(exit_code(&output), 1);
    let expected = "error: `README.md` is not a file ctxm manages in this project\n";
    assert_eq!(stderr_of(&output), expected);
}
