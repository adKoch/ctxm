//! JSON merge types from the CLI (TSK-108, REQ-005 §1.1): `template add` takes `json-override`
//! on a `.json` target, the apply uses it, and an invalid JSON side is a warning in the review
//! and in porcelain.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const SETTINGS: &str = ".claude/settings.json";

/// A library with template `settings`: `settings.json` added by `template add` with `json-override`.
fn settings_template() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", "");
    sandbox.commit();
    sandbox.project_file("settings.json", b"{\"model\": \"opus\", \"hooks\": {}}\n");
    succeeded(&sandbox, &["template", "new", "settings"]);
    let arguments = ["template", "add", "settings", "settings.json"];
    let options = ["--target", SETTINGS, "--merge-type", "json-override"];
    let added = succeeded(&sandbox, &[&arguments[..], &options[..]].concat());
    assert!(
        added.contains(&format!("{SETTINGS} (json-override) from")),
        "{added}"
    );
    sandbox
}

fn succeeded(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

#[test]
fn json_override_lets_the_fragments_values_win_and_keeps_the_projects_other_keys() {
    let sandbox = settings_template();
    sandbox.project_file(SETTINGS, b"{\"model\": \"haiku\", \"theme\": \"dark\"}\n");
    let output = sandbox.answering("y\n", &["apply", "settings"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let settings = sandbox.read(SETTINGS);
    for kept in ["\"opus\"", "\"theme\"", "\"hooks\""] {
        assert!(settings.contains(kept), "{kept} in:\n{settings}");
    }
    assert!(!settings.contains("haiku"), "{settings}");
}

#[test]
fn an_invalid_existing_json_file_is_a_warning_in_the_review_and_in_porcelain() {
    let sandbox = settings_template();
    sandbox.project_file(SETTINGS, b"{\"model\": \n");
    let porcelain = succeeded(&sandbox, &["--porcelain", "apply", "settings", "--dry-run"]);
    let warning = format!("warning\t{SETTINGS}\texisting-invalid-json");
    assert!(porcelain.lines().any(|line| line == warning), "{porcelain}");

    let output = sandbox.answering("y\n", &["apply", "settings"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let review = stdout_of(&output);
    let sentence = "warning: the existing file is invalid JSON, left unchanged";
    assert!(review.contains(sentence), "{review}");
    assert_eq!(sandbox.read(SETTINGS), "{\"model\": \n");
}
