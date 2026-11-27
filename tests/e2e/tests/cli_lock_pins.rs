//! A project ctxm 0.7 left (lock format 6, every template at one library commit) under a ctxm
//! that pins each template (REQ-010 §2.8, A1.4): the lock reads as commit pins, `status`,
//! `update` and `unapply` work on it as before, and a lock written again is format 8.

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::legacy_sandbox::locked_by_0_7;

const LOCK: &str = ".ctxm/ctxm.lock";

/// catches: a lock ctxm 0.7 wrote stops reading once the lock moves to format 8, or `status`
/// names a template's pin other than the commit the lock records.
#[test]
fn status_names_each_template_of_a_project_locked_by_0_7_at_its_commit() {
    let sandbox = locked_by_0_7();
    let commit = sandbox.library.head();

    let output = sandbox.run(&["status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    for template in ["coding", "nix"] {
        let line = format!("template {template} (commit {commit}, source local)");
        assert!(stdout.contains(&line), "{stdout}");
    }
}

/// catches: an update with nothing new rewrites a lock ctxm 0.7 wrote (in format 8), so a
/// project changes without a change in the library.
#[test]
fn update_finds_a_project_locked_by_0_7_up_to_date_and_writes_nothing() {
    let sandbox = locked_by_0_7();
    let before = snapshot_of(sandbox.home());

    let output = sandbox.answering("y\n", &["update"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(
        stdout_of(&output).contains("up to date"),
        "{}",
        stdout_of(&output)
    );
    assert_eq!(snapshot_of(sandbox.home()), before);
}

/// catches: taking a template out of a project ctxm 0.7 locked is refused, or the lock it
/// writes is not format 8 or loses the commit pin of the template left.
#[test]
fn unapplying_one_template_of_a_project_locked_by_0_7_writes_the_other_as_a_commit_pin() {
    let sandbox = locked_by_0_7();
    let commit = sandbox.library.head();

    let output = sandbox.answering("y\n", &["unapply", "--template", "nix"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let lock = sandbox.read(LOCK);
    assert!(lock.starts_with("version = 8\n"), "{lock}");
    let pin = format!("name = \"coding\"\nsource = \"local\"\ncommit = \"{commit}\"\n");
    assert!(lock.contains(&pin), "{lock}");
    assert!(!lock.contains("\"nix\""), "{lock}");
}
