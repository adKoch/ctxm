//! A project whose templates are pinned differently, for the tests of `ctxm update <template>`
//! (REQ-010 A1.3, A1.4): `coding` pinned to its latest release 2.1-b, `nix` never released.

use crate::apply_sandbox::{identifier_of, ApplySandbox};
use crate::expected_runs::agreed;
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
        agreed(&sandbox, &["apply", template]);
    }
    agreed(&sandbox, &["update"]);
    sandbox
}

/// The identifier a dry run of the command prints.
pub fn planned(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let dry = [arguments, &["--dry-run"]].concat();
    identifier_of(&sandbox.run(&dry))
}
