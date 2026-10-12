//! `ctxm diff` (TSK-030): local changes of managed files as a unified diff. The history is built
//! through the core, as no `apply` command existed yet. `--incoming` (TSK-035) and
//! `--original` (TSK-036) apply first.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::managed_project::write_managed_project;
use ctxm_e2e::unapply_sandbox::applied_team;
use ctxm_e2e::update_sandbox::{applied_rust, next_claude_md, FIRST_RULES, WITHOUT_OLD};

/// A sandbox whose `project/` holds `CLAUDE.md` and `notes.md` as ctxm wrote them: "one\ntwo\n".
fn managed_project() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    write_managed_project(&project, &["CLAUDE.md", "notes.md"], b"one\ntwo\n");
    (sandbox, project)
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
fn incoming_shows_what_an_update_would_change_and_writes_nothing() {
    let sandbox = applied_rust();
    next_claude_md(&sandbox, FIRST_RULES, "Short lines, plain words.");
    let before = sandbox.snapshot();

    let output = sandbox.run(&["diff", "--incoming"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let expected = "--- a/CLAUDE.md\n+++ b/CLAUDE.md\n@@ -4,4 +4,4 @@\n \n ## Style\n \n\
                    -Short lines for team core.\n+Short lines, plain words.\n";
    assert_eq!(stdout, expected);
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn incoming_for_one_file_shows_only_that_file() {
    let sandbox = applied_rust();
    sandbox.template("rust", WITHOUT_OLD);
    next_claude_md(&sandbox, FIRST_RULES, "Short lines, plain words.");

    let output = sandbox.run(&["diff", "--incoming", "old.md"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = "--- a/old.md\n+++ /dev/null\n@@ -1 +0,0 @@\n-# Old\n";
    assert_eq!(stdout_of(&output), expected);
    let unknown = sandbox.run(&["diff", "--incoming", "README.md"]);
    assert_eq!(exit_code(&unknown), 1);
    assert!(stderr_of(&unknown).contains("`README.md` is neither"));
}

#[test]
fn original_shows_the_stored_original_against_the_disk_and_writes_nothing() {
    let sandbox = applied_team();
    sandbox.project_file("run.sh", b"#!/bin/sh\nmine\n");
    let before = sandbox.snapshot();

    let output = sandbox.run(&["diff", "--original", "run.sh"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = "--- a/run.sh\n+++ b/run.sh\n@@ -1,2 +1,2 @@\n #!/bin/sh\n-make\n+mine\n";
    assert_eq!(stdout_of(&output), expected);
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn original_of_a_file_ctxm_created_or_without_a_file_is_refused() {
    let sandbox = applied_team();

    let created = sandbox.run(&["diff", "--original", "notes.md"]);
    let without_file = sandbox.run(&["diff", "--original"]);

    assert_eq!(exit_code(&created), 1);
    assert!(stderr_of(&created).contains("`notes.md` has no original"));
    assert_eq!(exit_code(&without_file), 1);
}

#[test]
fn a_file_ctxm_does_not_manage_is_refused() {
    let (sandbox, project) = managed_project();

    let output = run_in(&sandbox, &project, &["diff", "README.md"]);

    assert_eq!(exit_code(&output), 1);
    let expected = "error: `README.md` is not a file ctxm manages in this project\n";
    assert_eq!(stderr_of(&output), expected);
}
