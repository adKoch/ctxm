//! Projects for the JSON journey tests (REQ-005, ADR-020): template `tools` holds a
//! `.claude/settings.json` fragment and an `.mcp.json` fragment, applied to a project that has
//! both files. A test then edits the project, changes a fragment and runs the command.

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};

pub const SETTINGS: &str = ".claude/settings.json";
pub const MCP: &str = ".mcp.json";

pub const TEMPLATE: &str = r#"[[entry]]
fragment = "tools/settings.json"
target = ".claude/settings.json"

[[entry]]
fragment = "tools/mcp.json"
target = ".mcp.json"
"#;

/// The project's own settings, before the template is applied.
pub const OWN_SETTINGS: &str = "{\n    \"model\": \"opus\",\n    \"permissions\": {\n        \"allow\": [\"Bash(ls)\"]\n    }\n}\n";
/// The project's own MCP file, before the template is applied.
pub const OWN_MCP: &str =
    "{\n    \"mcpServers\": {\n        \"a\": {\"command\": \"a\"}\n    }\n}\n";

/// The settings fragment at the library's first commit: a permission and a `PreToolUse` hook.
pub const FRAGMENT_V1: &str = "{\n  \"permissions\": {\"allow\": [\"Bash(ls)\", \"Bash(git status)\"]},\n  \"hooks\": {\"PreToolUse\": [{\"matcher\": \"Bash\", \"hooks\": [{\"type\": \"command\", \"command\": \"echo pre\"}]}]}\n}\n";
pub const MCP_FRAGMENT: &str = "{\n  \"mcpServers\": {\"b\": {\"command\": \"b\"}}\n}\n";

/// Runs `arguments` answering `y`, fails the test unless it exits 0, and returns its stdout.
pub fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.answering("y\n", arguments);
    assert_eq!(
        exit_code(&output),
        0,
        "{arguments:?}: {}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    stdout_of(&output)
}

/// Template `tools` applied (answered `y`) onto a project that has its own settings and MCP file.
pub fn applied() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("tools", TEMPLATE);
    sandbox.fragment("tools/settings.json", FRAGMENT_V1.as_bytes());
    sandbox.fragment("tools/mcp.json", MCP_FRAGMENT.as_bytes());
    sandbox.commit();
    sandbox.project_file(SETTINGS, OWN_SETTINGS.as_bytes());
    sandbox.project_file(MCP, OWN_MCP.as_bytes());
    ok(&sandbox, &["apply", "tools"]);
    sandbox
}

/// `text` without any whitespace, for checks that ignore the layout.
pub fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}
