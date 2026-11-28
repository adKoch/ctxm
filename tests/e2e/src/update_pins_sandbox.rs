//! A project whose templates are pinned differently, for the tests of `ctxm update <template>`
//! (REQ-010 A1.3, A1.4): `coding` pinned to its latest release 2.1-b, `nix` never released.

use crate::apply_sandbox::{identifier_of, ApplySandbox};
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};
use crate::released_templates::{commit_template, release_each, CODING_AS_ACCEPTED};

/// The lock the sandbox's project keeps.
pub const LOCK: &str = ".ctxm/ctxm.lock";

/// `coding` released as 2.1-a, 2.1-b and 2.0 (the latest is 2.1-b), `nix` committed and never
/// released; both applied, then updated, so `coding` is pinned to 2.1-b and `nix` to a commit.
pub fn coding_at_2_1_b() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "nix", "its first commit");
    for template in ["coding", "nix"] {
        succeeded(&sandbox, &["apply", template]);
    }
    succeeded(&sandbox, &["update"]);
    sandbox
}

/// Runs the command answering `y` and expects exit 0.
pub fn succeeded(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.answering("y\n", arguments);
    assert_eq!(
        exit_code(&output),
        0,
        "{arguments:?}: {}",
        stderr_of(&output)
    );
    stdout_of(&output)
}

/// The identifier a dry run of the command prints.
pub fn planned(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let dry = [arguments, &["--dry-run"]].concat();
    identifier_of(&sandbox.run(&dry))
}
