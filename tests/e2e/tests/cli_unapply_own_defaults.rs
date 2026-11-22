//! `ctxm unapply` on a project whose own part reads a variable only a template's default fills
//! (REQ-011 §3): the part stays as it was rendered, from the defaults the lock keeps; a project
//! locked by ctxm 0.7, whose lock keeps none, is refused as before until an update records them.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::draft_sandbox::{
    applied_own_part_reading_a_default, ok, refused, LOCK_FILE, OWN_CLAUDE_MD, OWN_PART_RENDERED,
};

/// The lock ctxm 0.7 wrote for `applied_own_part_reading_a_default`, word for word: format 6,
/// which keeps no template defaults.
const LOCK_OF_0_7: &str = r#"version = 6

[values]

[[templates]]
name = "engine"
source = "local"
commit = "{commit}"

[[files]]
path = "CLAUDE.md"
templates = ["engine", "."]
merge_type = "markdown-merge"
executable = false
base = true
base_executable = false
"#;

/// The owner's file with the own part on it and the template's section taken out.
fn own_part_kept() -> String {
    format!("{OWN_CLAUDE_MD}\n{OWN_PART_RENDERED}")
}

/// `applied_own_part_reading_a_default` as ctxm 0.7 left it: the rest of `.ctxm/` is 0.7's too.
fn locked_by_0_7() -> ApplySandbox {
    let (sandbox, commit) = applied_own_part_reading_a_default();
    let lock = LOCK_OF_0_7.replace("{commit}", &commit);
    sandbox.project_file(LOCK_FILE, lock.as_bytes());
    sandbox
}

/// catches: unapplying every template refuses, or changes, an own part whose variable only a
/// template's default fills (REQ-011 acceptance 3), or leaves something of ctxm behind.
#[test]
fn an_own_part_reading_a_template_default_survives_unapplying_everything() {
    let (sandbox, _) = applied_own_part_reading_a_default();

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), own_part_kept());
    assert!(!sandbox.project().join(".ctxm").exists());
}

/// catches: the identifier of an unapply plan stops covering the kept defaults, so `--yes`
/// writes an own part the dry run did not show.
#[test]
fn the_identifier_of_a_dry_run_is_refused_once_the_kept_default_differs() {
    let (sandbox, _) = applied_own_part_reading_a_default();
    let identifier = identifier_of(&sandbox.run(&["unapply", "--dry-run"]));
    let lock = sandbox.read(LOCK_FILE);
    let other = lock.replace("engine = \"godot\"", "engine = \"unity\"");
    assert_ne!(other, lock);
    sandbox.project_file(LOCK_FILE, other.as_bytes());

    let message = refused(&sandbox, &["unapply", "--yes", &identifier]);

    assert!(message.contains("nothing was written"), "{message}");
}

/// catches: a lock that keeps no defaults (ctxm 0.7's) is unapplied with the variable left out
/// or empty, or the refusal writes something, or stops naming the way out.
#[test]
fn a_project_locked_by_0_7_is_refused_as_before_and_told_to_update_first() {
    let sandbox = locked_by_0_7();

    let message = refused(&sandbox, &["unapply"]);

    assert!(message.contains("undefined value"), "{message}");
    assert!(message.contains("run `ctxm update` first"), "{message}");
}

/// catches: an update of a project locked by 0.7 counts as up to date and never records the
/// defaults, so its own part could not leave ctxm at all.
#[test]
fn an_update_records_the_defaults_so_a_project_locked_by_0_7_can_be_unapplied() {
    let sandbox = locked_by_0_7();
    let identifier = identifier_of(&sandbox.run(&["update", "--dry-run"]));
    ok(&sandbox, &["update", "--yes", &identifier]);

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), own_part_kept());
    assert!(!sandbox.project().join(".ctxm").exists());
}
