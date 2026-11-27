//! A command that would ask, started with descriptor 1 closed (not a broken pipe): its review
//! cannot be shown, so it refuses before it plans or asks, exits 1 and writes nothing. A
//! `--yes <id>` run asks nothing and goes on.

use ctxm_e2e::apply_sandbox::{identifier_of, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::unapply_sandbox::applied_team;
use ctxm_e2e::update_sandbox::{applied_rust, committed_rust, next_claude_md};

/// Runs `arguments` answered `y` with stdout closed; checks the one-line refusal and that the
/// home (the project, its history, the registry of projects) is as it was.
fn refused_with_stdout_closed(sandbox: &ApplySandbox, arguments: &[&str]) {
    let before = snapshot_of(sandbox.home());
    let output = sandbox.answering_with_stdout_closed("y\n", arguments);
    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{arguments:?}: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "{arguments:?}: {stderr}");
    assert!(stderr.starts_with("error: "), "{arguments:?}: {stderr}");
    assert!(
        stderr.contains("output is closed"),
        "{arguments:?}: {stderr}"
    );
    assert_eq!(snapshot_of(sandbox.home()), before, "{arguments:?}");
}

// catches: `apply` with stdout closed asking all the same, and writing the project on `y`
// although its review went nowhere.
#[test]
fn apply_refuses_when_its_review_cannot_be_shown() {
    refused_with_stdout_closed(&committed_rust(), &["apply", "rust"]);
}

// catches: `update` with stdout closed writing the project on `y` unreviewed.
#[test]
fn update_refuses_when_its_review_cannot_be_shown() {
    let sandbox = applied_rust();
    next_claude_md(&sandbox, "Be exact.", "Short lines.");
    refused_with_stdout_closed(&sandbox, &["update"]);
}

// catches: `unapply` with stdout closed writing the project on `y` unreviewed.
#[test]
fn unapply_refuses_when_its_review_cannot_be_shown() {
    refused_with_stdout_closed(&applied_team(), &["unapply", "run.sh"]);
}

// catches: the refusal taking a deliberate `>/dev/null` for a closed stdout.
#[test]
fn apply_with_its_output_sent_to_dev_null_still_writes() {
    let sandbox = committed_rust();
    let output = sandbox.answering_with_stdout_discarded("y\n", &["apply", "rust"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(sandbox.read("CLAUDE.md").contains("Be precise."));
}

// catches: the refusal stopping a `--yes <id>` run, which asks nothing about a review its dry run
// showed already (a parent starting ctxm with its output discarded).
#[test]
fn apply_with_the_identifier_of_a_shown_dry_run_writes_with_stdout_closed() {
    let sandbox = committed_rust();
    let identifier = identifier_of(&sandbox.run(&["apply", "rust", "--dry-run"]));
    let output = sandbox.answering_with_stdout_closed("", &["apply", "rust", "--yes", &identifier]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(sandbox.read("CLAUDE.md").contains("Be precise."));
}
