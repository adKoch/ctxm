//! What `ctxm unapply` refuses (TSK-036): each with a named error, exit code 1 and nothing
//! written; and a registry that cannot be saved after the write.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::{applied_team, registry};
use ctxm_e2e::update_sandbox::{applied_rust, next_claude_md, FIRST_RULES, FIRST_STYLE};

/// Runs `ctxm <arguments>` answered `y`, expects exit 1 with `named` in the error and the
/// project unchanged.
fn refused(sandbox: &ApplySandbox, arguments: &[&str], named: &str) {
    let before = sandbox.snapshot();
    let output = sandbox.answering("y\n", arguments);
    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    assert!(stderr.contains(named), "{named} in:\n{stderr}");
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_project_without_a_history_is_refused() {
    let sandbox = ApplySandbox::empty();
    sandbox.project_file("CLAUDE.md", b"# Mine\n");
    refused(&sandbox, &["unapply"], "is not managed by ctxm");
}

#[test]
fn a_file_the_history_does_not_list_is_refused() {
    let sandbox = applied_team();
    sandbox.project_file("README.md", b"# Readme\n");
    refused(
        &sandbox,
        &["unapply", "README.md"],
        "`README.md` is not a file ctxm manages",
    );
}

#[test]
fn a_conflicted_file_points_to_resolve() {
    let sandbox = applied_rust();
    let edited = sandbox
        .read("CLAUDE.md")
        .replace(FIRST_RULES, "Be careful.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    next_claude_md(&sandbox, "Be exact.", FIRST_STYLE);
    let update = sandbox.answering("y\n", &["update"]);
    assert_eq!(exit_code(&update), 2, "{}", stderr_of(&update));
    refused(&sandbox, &["unapply"], "`ctxm resolve CLAUDE.md`");
    refused(
        &sandbox,
        &["unapply", "--take-original", "CLAUDE.md"],
        "`ctxm resolve CLAUDE.md`",
    );
}

#[test]
fn take_original_of_a_file_ctxm_created_is_refused() {
    let sandbox = applied_team();
    refused(
        &sandbox,
        &["unapply", "--take-original", "notes.md"],
        "`notes.md` has no original to take back: ctxm created it",
    );
}

#[test]
fn take_original_without_a_file_is_refused() {
    let sandbox = applied_team();
    refused(
        &sandbox,
        &["unapply", "--take-original"],
        "`--take-original` takes one file's original back",
    );
}

#[test]
fn a_registry_that_cannot_be_saved_still_reports_what_was_written() {
    let sandbox = applied_team();
    let folder = sandbox.home().join(".local/share/ctxm");
    set_mode(&folder, 0o555);
    let output = sandbox.answering("y\n", &["unapply"]);
    set_mode(&folder, 0o755);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(!sandbox.project().join(".ctxm").exists());
    let stdout = stdout_of(&output);
    assert!(stdout.contains("Unapplied template team"), "{stdout}");
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("could not be taken out of the registry"),
        "{stderr}"
    );
    assert!(registry(&sandbox).contains("team"));
}

fn set_mode(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("permissions set");
}
