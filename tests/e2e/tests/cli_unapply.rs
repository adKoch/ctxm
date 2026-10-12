//! `ctxm unapply` (TSK-036): the originals come back with the user's edits, created files go,
//! and nothing of ctxm is left; one file at a time; porcelain.

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::{
    applied_team, edit_own_part, is_executable, registry, ORIGINAL_CLAUDE_MD, ORIGINAL_RUN_SH,
};

#[test]
fn unapply_restores_the_originals_with_the_edit_and_leaves_nothing_of_ctxm() {
    let sandbox = applied_team();
    edit_own_part(&sandbox);
    assert!(registry(&sandbox).contains("team"));

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let restored = ORIGINAL_CLAUDE_MD.replace("Run make.", "Run make all.");
    assert_eq!(sandbox.read("CLAUDE.md"), restored);
    assert_eq!(sandbox.read("run.sh"), ORIGINAL_RUN_SH);
    assert!(is_executable(&sandbox, "run.sh"));
    assert!(!sandbox.project().join("notes.md").exists());
    assert!(!sandbox.project().join(".ctxm").exists());
    assert!(
        !registry(&sandbox).contains("team"),
        "{}",
        registry(&sandbox)
    );
    let stdout = stdout_of(&output);
    assert!(
        stdout.starts_with("unapply template team (commit "),
        "{stdout}"
    );
    assert!(
        stdout.contains("nothing of ctxm is left in the project."),
        "{stdout}"
    );
}

#[test]
fn one_file_is_given_back_and_the_others_stay_managed() {
    let sandbox = applied_team();

    let output = sandbox.answering("y\n", &["unapply", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), ORIGINAL_CLAUDE_MD);
    assert!(sandbox.read("run.sh").contains("cargo build"));
    let status = stdout_of(&sandbox.run(&["status"]));
    assert!(!status.contains("CLAUDE.md"), "{status}");
    assert!(
        status.contains("notes.md") && status.contains("run.sh"),
        "{status}"
    );
    assert!(registry(&sandbox).contains("team"));
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains("Unapplied 1 file; template team still manages 2 files."),
        "{stdout}"
    );
}

#[test]
fn the_last_file_given_back_takes_the_template_out_of_the_project_and_registry() {
    let sandbox = applied_team();
    for file in ["CLAUDE.md", "notes.md"] {
        let output = sandbox.answering("y\n", &["unapply", file]);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    }

    let last = sandbox.answering("y\n", &["unapply", "run.sh"]);

    assert_eq!(exit_code(&last), 0, "{}", stderr_of(&last));
    assert!(!sandbox.project().join(".ctxm").exists());
    assert!(!registry(&sandbox).contains("team"));
    assert!(stdout_of(&last).contains("nothing of ctxm is left"));
}

#[test]
fn take_original_gives_the_file_back_as_it_was_and_it_leaves_the_history() {
    let sandbox = applied_team();
    edit_own_part(&sandbox);
    ctxm_e2e::unapply_sandbox::make_plain(&sandbox, "run.sh");
    sandbox.project_file("run.sh", b"#!/bin/sh\ncargo build --release\n");

    let output = sandbox.answering("y\n", &["unapply", "--take-original", "run.sh"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("run.sh"), ORIGINAL_RUN_SH);
    assert!(is_executable(&sandbox, "run.sh"));
    let status = stdout_of(&sandbox.run(&["status"]));
    assert!(!status.contains("run.sh"), "{status}");
    let stdout = stdout_of(&output);
    assert!(
        stdout.starts_with("take the original of run.sh, discarding your edits"),
        "{stdout}"
    );
    assert!(sandbox.read("CLAUDE.md").contains("Run make all."));
}

#[test]
fn porcelain_prints_the_plan_records_then_what_is_left() {
    let sandbox = applied_team();

    let output = sandbox.answering("y\n", &["--porcelain", "unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines[0].starts_with("plan\tteam\tlocal\t"), "{stdout}");
    for record in [
        "change\tCLAUDE.md\trestore\tmarkdown-merge\tplain",
        "change\tnotes.md\tremove\tmarkdown-merge\tplain",
        "change\trun.sh\trestore\treplace\texecutable",
        "mark\trun.sh\texecutable",
    ] {
        assert!(lines.contains(&record), "{record} in:\n{stdout}");
    }
    let last = lines.last().expect("records");
    assert!(last.starts_with("unapplied\tteam\tlocal\t"), "{stdout}");
    assert!(last.ends_with("\t0\tremoved"), "{stdout}");
}
