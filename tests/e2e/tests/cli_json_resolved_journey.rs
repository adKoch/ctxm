//! Milestone 1 of release 0.5 (REQ-005, ADR-020), the owner's smoke test of v0.5.0 (TSK-124): a
//! JSON conflict resolved with the project's or the template's value, then `ctxm unapply`.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::exit_code;
use ctxm_e2e::expected_runs::agreed;
use ctxm_e2e::json_sandbox::{
    applied, squeezed, FRAGMENT_V1, MCP, OWN_MCP, OWN_SETTINGS, SETTINGS,
};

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
    agreed(sandbox, &["update"]);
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

    let output = agreed(&sandbox, &["unapply"]);

    let reason = "kept as it is: your edits conflict with removing the template's part";
    assert!(output.contains(reason), "{output}");
    assert_eq!(sandbox.read(SETTINGS), resolved);
    assert_eq!(
        sandbox.read(&format!(".ctxm/base/{SETTINGS}")),
        OWN_SETTINGS
    );
    agreed(&sandbox, &["unapply", "--take-original", SETTINGS]);
    assert_eq!(sandbox.read(SETTINGS), OWN_SETTINGS);
}

#[test]
fn unapply_takes_out_a_key_resolved_with_the_templates_value() {
    let sandbox = resolved_keeping("theirs");

    agreed(&sandbox, &["unapply"]);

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
