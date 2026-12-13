//! Shared format-2 preset library sandbox for REQ-014 CLI end-to-end tests.

use std::fs;
use std::process::Output;

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};
use crate::release_tags::{release, ReleaseTag};

const AGENT_MANIFEST: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".default"
rules_file = "RULES.md"
x = "base"
y = "default-y"

[[entry]]
fragment = "agent/planner.md"
target = "{{ agent_dir }}/agents/planner.md"
merge-type = "replace"
render = true

[[entry]]
fragment = "agent/rules.md"
target = "{{ rules_file }}"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "agent/gitignore"
target = ".gitignore"
merge-type = "append-unique"
"#;

/// Builds a library with released format-2 template `agent@1.0` and library presets `claude`,
/// `antigravity`, `p1`, and `p2`.
pub fn agent_sandbox() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().exact();
    sandbox.template("agent", AGENT_MANIFEST);
    sandbox.fragment("agent/planner.md", b"planner: x={{ x }}, y={{ y }}\n");
    sandbox.fragment(
        "agent/rules.md",
        b"# {{ rules_file }}\nx={{ x }} y={{ y }}\n",
    );
    sandbox.fragment("agent/gitignore", b"ctxm/tmp/\n");
    write_preset(
        &sandbox,
        "claude",
        "agent_dir = \".claude\"\nrules_file = \"CLAUDE.md\"\n",
    );
    write_preset(
        &sandbox,
        "antigravity",
        "agent_dir = \".agent\"\nrules_file = \"AGENTS.md\"\n",
    );
    write_preset(&sandbox, "p1", "x = \"one\"\ny = \"from-p1\"\n");
    write_preset(&sandbox, "p2", "x = \"two\"\n");
    sandbox.commit();
    release_head(&sandbox, "agent", "1.0");
    sandbox
}

/// Tags `template@version` on the library's current HEAD commit.
pub fn release_head(sandbox: &ApplySandbox, template: &str, version: &str) {
    let head = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&head, template, version).at(1_700_000_000),
    );
}

/// Writes `local/presets/<name>.toml` with the given `[variables]` body.
pub fn write_preset(sandbox: &ApplySandbox, name: &str, variables_toml: &str) {
    let path = format!("local/presets/{name}.toml");
    let body = format!("[variables]\n{variables_toml}");
    sandbox.library.write(&path, body.as_bytes());
}

/// Runs `ctxm` answering `y\n`, asserting exit 0 and returning stdout.
pub fn apply_yes(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.answering("y\n", arguments);
    assert_eq!(exit_code(&output), 0, "stderr: {}", stderr_of(&output));
    stdout_of(&output)
}

/// Runs `ctxm` expecting exit 1 with `needle` in stderr.
pub fn assert_refused(sandbox: &ApplySandbox, arguments: &[&str], needle: &str) -> Output {
    let output = sandbox.answering("y\n", arguments);
    assert_eq!(exit_code(&output), 1, "expected refusal for {arguments:?}");
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains(needle),
        "expected `{needle}` in stderr:\n{stderr}"
    );
    output
}

/// Reads the sandbox's `registry.toml` if it exists.
pub fn registry_text(sandbox: &ApplySandbox) -> String {
    fs::read_to_string(sandbox.registry_file()).unwrap_or_default()
}
