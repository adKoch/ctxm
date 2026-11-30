//! `ctxm update` and `ctxm diff --incoming` (TSK-035) refused: each says why, writes nothing and
//! exits 1.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::library_repo::manifest_path;
use ctxm_e2e::update_sandbox::{applied_rust, lock_without_templates};

const COMMANDS: [&[&str]; 2] = [&["update"], &["diff", "--incoming"]];

/// Runs each command with the answer `y` and checks the refusal names `reason`.
fn refused_with(sandbox: &ApplySandbox, reason: &str) {
    let before = sandbox.snapshot();
    for arguments in COMMANDS {
        let output = sandbox.answering("y\n", arguments);
        assert_eq!(exit_code(&output), 1, "{arguments:?}");
        let stderr = stderr_of(&output);
        assert!(stderr.contains(reason), "{arguments:?}: {stderr}");
        assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
    }
}

#[test]
fn a_project_without_a_history_is_not_managed() {
    let sandbox = ApplySandbox::empty();
    sandbox.project_file("CLAUDE.md", b"# Mine\n");
    refused_with(&sandbox, "is not managed by ctxm");
}

#[test]
fn a_history_that_names_no_template_has_nothing_to_update() {
    let sandbox = applied_rust();
    lock_without_templates(&sandbox);
    refused_with(&sandbox, "no template is applied to this project");
}

#[test]
fn a_template_the_library_no_longer_has_is_named() {
    let sandbox = applied_rust();
    sandbox.library.remove(&manifest_path("rust"));
    sandbox.commit();
    refused_with(&sandbox, "template `rust` does not exist");
}
