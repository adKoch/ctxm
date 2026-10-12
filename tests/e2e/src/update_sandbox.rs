//! Projects for the `ctxm update` and `ctxm diff --incoming` tests: an `ApplySandbox` whose
//! template `rust` was applied through the binary at the library's first commit. A test then
//! edits the project, changes the library (`next_claude_md`), and runs the command.

use ctxm_core::history::{render_lock, History};

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of};

/// `CLAUDE.md` (two sections), an executable `check.sh`, and `old.md`, which a later commit can
/// drop.
pub const RUST_TEMPLATE: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "rust/check.sh"
target = "check.sh"

[[entry]]
fragment = "rust/old.md"
target = "old.md"
"#;

/// The template without `old.md`.
pub const WITHOUT_OLD: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "rust/check.sh"
target = "check.sh"
"#;

pub const FIRST_RULES: &str = "Be precise.";
pub const FIRST_STYLE: &str = "Short lines for team {{ team }}.";

/// `CLAUDE.md` with a rules and a style section.
pub fn claude_md(rules: &str, style: &str) -> String {
    format!("## Rules\n\n{rules}\n\n## Style\n\n{style}\n")
}

/// Template `rust` committed once and applied to the empty project (answered `y`).
pub fn applied_rust() -> ApplySandbox {
    let sandbox = committed_rust();
    let output = sandbox.answering("y\n", &["apply", "rust"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    sandbox
}

/// Template `rust` committed once in the library; applied nowhere yet.
pub fn committed_rust() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", RUST_TEMPLATE);
    sandbox.fragment(
        "rust/CLAUDE.md",
        claude_md(FIRST_RULES, FIRST_STYLE).as_bytes(),
    );
    sandbox.executable_fragment("rust/check.sh", b"#!/bin/sh\ncargo check\n");
    sandbox.fragment("rust/old.md", b"# Old\n");
    sandbox.commit();
    sandbox
}

/// Replaces the project's lock with one that names no template (a hand-written history).
pub fn lock_without_templates(sandbox: &ApplySandbox) {
    let lock = render_lock(&History::default()).expect("an empty history renders");
    sandbox.project_file(".ctxm/ctxm.lock", lock.as_bytes());
}

/// Commits the library's `rust/CLAUDE.md` with these sections; returns the commit id.
pub fn next_claude_md(sandbox: &ApplySandbox, rules: &str, style: &str) -> String {
    sandbox.fragment("rust/CLAUDE.md", claude_md(rules, style).as_bytes());
    sandbox.commit()
}
