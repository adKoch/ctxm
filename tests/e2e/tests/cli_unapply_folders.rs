//! `ctxm unapply` gives back the folders as they were (DEF-002, TSK-045): the folders the apply
//! created go, the user's stay; and the review says when a restore removes an executable bit.

use std::fs;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::is_executable;

/// A template `nested` whose one entry targets `.claude/hooks/a.sh`; nothing applied yet.
fn nested() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let entry = "[[entry]]\nfragment = \"n/a.sh\"\ntarget = \".claude/hooks/a.sh\"\n";
    sandbox.template("nested", entry);
    sandbox.fragment("n/a.sh", b"echo a\n");
    sandbox.commit();
    sandbox
}

fn apply_then_unapply(sandbox: &ApplySandbox) {
    for arguments in [&["apply", "nested"][..], &["unapply"]] {
        let output = sandbox.answering("y\n", arguments);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    }
}

#[test]
fn an_empty_folder_the_user_had_stays() {
    let sandbox = nested();
    fs::create_dir(sandbox.project().join(".claude")).expect("folder");

    apply_then_unapply(&sandbox);

    let left = sandbox.snapshot();
    assert!(sandbox.project().join(".claude").is_dir());
    assert!(!sandbox.project().join(".claude/hooks").exists());
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_folder_with_the_users_file_stays_with_it() {
    let sandbox = nested();
    sandbox.project_file(".claude/hooks/mine.sh", b"mine\n");

    apply_then_unapply(&sandbox);

    assert_eq!(sandbox.read(".claude/hooks/mine.sh"), "mine\n");
    assert!(!sandbox.project().join(".claude/hooks/a.sh").exists());
}

#[test]
fn a_folder_the_user_filled_after_the_apply_stays() {
    let sandbox = nested();
    let output = sandbox.answering("y\n", &["apply", "nested"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    sandbox.project_file(".claude/hooks/mine.sh", b"mine\n");

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read(".claude/hooks/mine.sh"), "mine\n");
    assert!(!sandbox.project().join(".claude/hooks/a.sh").exists());
}

/// The template makes the user's plain `run.sh` executable.
fn made_executable() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let entry =
        "[[entry]]\nfragment = \"t/run.sh\"\ntarget = \"run.sh\"\nmerge-type = \"replace\"\n";
    sandbox.template("tool", entry);
    sandbox.executable_fragment("t/run.sh", b"#!/bin/sh\ncargo build\n");
    sandbox.commit();
    sandbox.project_file("run.sh", b"#!/bin/sh\nmake\n");
    let output = sandbox.answering("y\n", &["apply", "tool"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(is_executable(&sandbox, "run.sh"));
    sandbox
}

#[test]
fn the_review_says_when_the_restore_removes_the_executable_bit() {
    let sandbox = made_executable();

    let review = sandbox.run(&["unapply", "--dry-run"]);
    let porcelain = sandbox.run(&["--porcelain", "unapply", "--dry-run"]);
    let original = sandbox.run(&["unapply", "--take-original", "run.sh", "--dry-run"]);

    let line = "restore    run.sh (replace, EXECUTABLE BIT REMOVED)";
    assert!(stdout_of(&review).contains(line), "{}", stdout_of(&review));
    assert!(
        stdout_of(&original).contains(line),
        "{}",
        stdout_of(&original)
    );
    let record = "change\trun.sh\trestore\treplace\tcleared";
    assert!(
        stdout_of(&porcelain).contains(record),
        "{}",
        stdout_of(&porcelain)
    );
}
