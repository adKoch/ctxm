//! Milestone 1 of release 0.5 (REQ-005, ADR-020): the demo as a user runs it. A template with a
//! `.claude/settings.json` fragment and an `.mcp.json` fragment is applied to a project that has
//! both files, updated after a template change and a local edit (a same-key clash is a conflict,
//! `ctxm resolve` marks it done), and unapplied.

// Over 200 lines (clean code 11): TSK-124 kept its tests in scope; split proposed.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const SETTINGS: &str = ".claude/settings.json";
const MCP: &str = ".mcp.json";

const TEMPLATE: &str = r#"[[entry]]
fragment = "tools/settings.json"
target = ".claude/settings.json"

[[entry]]
fragment = "tools/mcp.json"
target = ".mcp.json"
"#;

const OWN_SETTINGS: &str = "{\n    \"model\": \"opus\",\n    \"permissions\": {\n        \"allow\": [\"Bash(ls)\"]\n    }\n}\n";
const OWN_MCP: &str = "{\n    \"mcpServers\": {\n        \"a\": {\"command\": \"a\"}\n    }\n}\n";

const FRAGMENT_V1: &str = "{\n  \"permissions\": {\"allow\": [\"Bash(ls)\", \"Bash(git status)\"]},\n  \"hooks\": {\"PreToolUse\": [{\"matcher\": \"Bash\", \"hooks\": [{\"type\": \"command\", \"command\": \"echo pre\"}]}]}\n}\n";
const MCP_FRAGMENT: &str = "{\n  \"mcpServers\": {\"b\": {\"command\": \"b\"}}\n}\n";

fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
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
fn applied() -> ApplySandbox {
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

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

#[test]
fn apply_merges_into_both_existing_files_and_keeps_layout() {
    let sandbox = applied();
    let settings = sandbox.read(SETTINGS);
    let start = "{\n    \"model\": \"opus\",\n    \"permissions\": {";
    assert!(settings.starts_with(start), "{settings}");
    let flat = squeezed(&settings);
    assert!(
        flat.contains("\"Bash(ls)\",\"Bash(gitstatus)\""),
        "{settings}"
    );
    assert!(flat.contains("\"echopre\""), "{settings}");
    assert_eq!(settings.matches("Bash(ls)").count(), 1, "{settings}");
    let mcp = sandbox.read(MCP);
    assert!(mcp.contains("\"a\"") && mcp.contains("\"b\""), "{mcp}");
    assert!(mcp.find("\"a\"") < mcp.find("\"b\""), "{mcp}");
}

#[test]
fn update_keeps_a_local_permission_and_brings_the_new_hook_without_conflict() {
    let sandbox = applied();
    let edited = sandbox
        .read(SETTINGS)
        .replace("\"Bash(ls)\",", "\"Bash(ls)\", \"Bash(mine)\",");
    sandbox.project_file(SETTINGS, edited.as_bytes());
    sandbox.fragment(
        "tools/settings.json",
        FRAGMENT_V1
            .replace("\"hooks\"", "\"env\": {\"A\": \"1\"},\n  \"hooks\"")
            .as_bytes(),
    );
    sandbox.commit();

    let output = sandbox.answering("y\n", &["update"]);
    assert_eq!(
        exit_code(&output),
        0,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    let settings = sandbox.read(SETTINGS);
    assert!(
        settings.contains("Bash(mine)") && settings.contains("\"A\""),
        "{settings}"
    );
    assert!(!settings.contains("<<<<<<<"), "{settings}");
    assert!(
        settings.starts_with("{\n    \"model\": \"opus\""),
        "{settings}"
    );
}

#[test]
fn a_key_both_sides_changed_is_a_conflict_that_resolve_marks_done() {
    let sandbox = ApplySandbox::empty();
    sandbox.template("tools", TEMPLATE);
    sandbox.fragment(
        "tools/settings.json",
        b"{\n  \"model\": \"sonnet\",\n  \"x\": 1\n}\n",
    );
    sandbox.fragment("tools/mcp.json", MCP_FRAGMENT.as_bytes());
    sandbox.commit();
    ok(&sandbox, &["apply", "tools"]);
    let edited = sandbox.read(SETTINGS).replace("\"sonnet\"", "\"mine\"");
    sandbox.project_file(SETTINGS, edited.as_bytes());
    sandbox.fragment(
        "tools/settings.json",
        b"{\n  \"model\": \"opus\",\n  \"x\": 1\n}\n",
    );
    sandbox.commit();

    let output = sandbox.answering("y\n", &["update"]);
    assert_eq!(
        exit_code(&output),
        2,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    let conflicted = sandbox.read(SETTINGS);
    for part in ["<<<<<<<", "\"mine\"", "\"opus\"", ">>>>>>>"] {
        assert!(conflicted.contains(part), "{part} in {conflicted}");
    }
    let early = sandbox.run(&["resolve", SETTINGS]);
    assert_ne!(
        exit_code(&early),
        0,
        "resolve must refuse while markers remain"
    );

    sandbox.project_file(SETTINGS, b"{\n  \"model\": \"mine\",\n  \"x\": 1\n}\n");
    let resolved = sandbox.run(&["resolve", SETTINGS]);
    assert_eq!(
        exit_code(&resolved),
        0,
        "{}{}",
        stdout_of(&resolved),
        stderr_of(&resolved)
    );
    assert!(!stdout_of(&sandbox.run(&["status"])).contains("conflicted"));
}

#[test]
fn unapply_takes_the_templates_part_out_and_keeps_the_projects_own() {
    let sandbox = applied();
    let with_c = sandbox
        .read(MCP)
        .replace("\"b\":", "\"c\": {\"command\": \"c\"},\n        \"b\":");
    sandbox.project_file(MCP, with_c.as_bytes());

    let output = sandbox.answering("y\n", &["unapply"]);
    assert_eq!(
        exit_code(&output),
        0,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    let mcp = sandbox.read(MCP);
    assert!(
        mcp.contains("\"a\"") && mcp.contains("\"c\"") && !mcp.contains("\"b\""),
        "{mcp}"
    );
    assert_eq!(sandbox.read(SETTINGS), OWN_SETTINGS);
}

/// The owner's smoke test of v0.5.0 (TSK-124): the template adds `env.LEVEL`, both sides then
/// change it differently, and the conflict is resolved keeping `level` (`mine` or `theirs`).
fn resolved_keeping(level: &str) -> ApplySandbox {
    let sandbox = applied();
    template_adds_env_and_project_adds_a_permission(&sandbox);
    both_sides_change_the_level(&sandbox);
    resolve_with_the_level(&sandbox, level);
    sandbox
}

fn template_adds_env_and_project_adds_a_permission(sandbox: &ApplySandbox) {
    template_changes_to(sandbox, &fragment_with_level("1"));
    let mine = sandbox
        .read(SETTINGS)
        .replace("\"Bash(ls)\",", "\"Bash(ls)\", \"Bash(mine)\",");
    sandbox.project_file(SETTINGS, mine.as_bytes());
    ok(sandbox, &["update"]);
}

fn template_changes_to(sandbox: &ApplySandbox, settings: &str) {
    sandbox.fragment("tools/settings.json", settings.as_bytes());
    sandbox.commit();
}

fn fragment_with_level(level: &str) -> String {
    let env = format!("\"env\": {{\"LEVEL\": \"{level}\"}},\n  \"hooks\"");
    FRAGMENT_V1
        .replace("echo pre", "echo v2")
        .replace("\"hooks\"", &env)
}

const LEVEL_1: &str = "\"LEVEL\": \"1\"";
const LEVEL_MINE: &str = "\"LEVEL\": \"mine\"";

fn both_sides_change_the_level(sandbox: &ApplySandbox) {
    let mine = sandbox.read(SETTINGS).replace(LEVEL_1, LEVEL_MINE);
    sandbox.project_file(SETTINGS, mine.as_bytes());
    template_changes_to(sandbox, &fragment_with_level("theirs"));
    assert_eq!(exit_code(&sandbox.answering("y\n", &["update"])), 2);
}

/// The user keeps the conflict's ours section, sets `LEVEL` to `level` and runs `ctxm resolve`.
fn resolve_with_the_level(sandbox: &ApplySandbox, level: &str) {
    let resolved = ours_section_kept(&sandbox.read(SETTINGS))
        .replace(LEVEL_MINE, &format!("\"LEVEL\": \"{level}\""));
    sandbox.project_file(SETTINGS, resolved.as_bytes());
    assert_eq!(exit_code(&sandbox.run(&["resolve", SETTINGS])), 0);
}

/// The conflicted text with its markers, original and theirs sections deleted.
fn ours_section_kept(conflicted: &str) -> String {
    let mut kept = String::new();
    let mut in_other_sections = false;
    for line in conflicted.split_inclusive('\n') {
        if line.starts_with("|||||||") {
            in_other_sections = true;
        } else if line.starts_with(">>>>>>>") {
            in_other_sections = false;
        } else if !in_other_sections && !line.starts_with("<<<<<<<") {
            kept.push_str(line);
        }
    }
    kept
}

#[test]
fn unapply_keeps_a_file_resolved_with_the_projects_value_and_take_original_ends_it() {
    let sandbox = resolved_keeping("mine");
    let resolved = sandbox.read(SETTINGS);

    let output = ok(&sandbox, &["unapply"]);

    let reason = "kept as it is: your edits conflict with removing the template's part";
    assert!(output.contains(reason), "{output}");
    assert_eq!(sandbox.read(SETTINGS), resolved);
    assert_eq!(
        sandbox.read(&format!(".ctxm/base/{SETTINGS}")),
        OWN_SETTINGS
    );
    ok(&sandbox, &["unapply", "--take-original", SETTINGS]);
    assert_eq!(sandbox.read(SETTINGS), OWN_SETTINGS);
}

#[test]
fn unapply_takes_out_a_key_resolved_with_the_templates_value() {
    let sandbox = resolved_keeping("theirs");

    ok(&sandbox, &["unapply"]);

    let settings = sandbox.read(SETTINGS);
    for gone in ["git status", "echo v2", "env", "LEVEL"] {
        assert!(!settings.contains(gone), "{gone} in {settings}");
    }
    let flat = squeezed(&settings);
    assert!(flat.contains("[\"Bash(ls)\",\"Bash(mine)\"]"), "{settings}");
    assert!(
        settings.starts_with("{\n    \"model\": \"opus\""),
        "{settings}"
    );
    assert_eq!(sandbox.read(MCP), OWN_MCP);
}
