//! Release 0.5.1 (TSK-125, TSK-129, ADR-020 amendment 1): a settings hook replaced differently by
//! the project and the template is a conflict `ctxm resolve` ends; replaced the same way it stays
//! once and clean, also when the template adds another entry next to it.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::agreed;
use ctxm_e2e::json_sandbox::SETTINGS;

const TEMPLATE: &str =
    "[[entry]]\nfragment = \"tools/settings.json\"\ntarget = \".claude/settings.json\"\n";

fn stop(commands: &[&str]) -> String {
    let entries: Vec<String> = commands
        .iter()
        .map(|c| format!("{{\"hooks\": [{{\"type\": \"command\", \"command\": \"{c}\"}}]}}"))
        .collect();
    format!(
        "{{\n  \"hooks\": {{\"Stop\": [{}]}}\n}}\n",
        entries.join(", ")
    )
}

/// Template and project both start with `echo finished`; then the project edits its file to
/// `mine` and the template changes to `theirs`; returns the `update` output.
fn updated(mine: &[&str], theirs: &[&str]) -> (ApplySandbox, std::process::Output) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("tools", TEMPLATE);
    sandbox.fragment("tools/settings.json", stop(&["echo finished"]).as_bytes());
    sandbox.commit();
    agreed(&sandbox, &["apply", "tools"]);
    sandbox.project_file(SETTINGS, stop(mine).as_bytes());
    sandbox.fragment("tools/settings.json", stop(theirs).as_bytes());
    sandbox.commit();
    let output = sandbox.answering("y\n", &["update"]);
    (sandbox, output)
}

#[test]
fn a_hook_replaced_differently_is_a_conflict_that_resolve_ends() {
    let (sandbox, output) = updated(&["echo mine"], &["echo theirs"]);
    let shown = format!("{}{}", stdout_of(&output), stderr_of(&output));
    assert_eq!(exit_code(&output), 2, "{shown}");
    let file = sandbox.read(SETTINGS);
    assert!(file.contains("<<<<<<<"), "{file}");
    assert!(stdout_of(&sandbox.run(&["status"])).contains("conflicted"));
    sandbox.project_file(SETTINGS, stop(&["echo mine"]).as_bytes());
    let resolved = sandbox.run(&["resolve", SETTINGS]);
    assert_eq!(exit_code(&resolved), 0, "{}", stderr_of(&resolved));
    assert!(!stdout_of(&sandbox.run(&["status"])).contains("conflicted"));
}

#[test]
fn a_hook_replaced_the_same_way_stays_once_and_clean() {
    let (sandbox, output) = updated(&["echo same"], &["echo same"]);
    assert_eq!(
        exit_code(&output),
        0,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    assert_eq!(sandbox.read(SETTINGS).matches("echo same").count(), 1);
}

#[test]
fn the_same_replacement_with_one_more_template_hook_is_the_union_without_conflict() {
    let (sandbox, output) = updated(&["echo same"], &["echo same", "echo extra"]);
    assert_eq!(
        exit_code(&output),
        0,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    let file = sandbox.read(SETTINGS);
    assert!(!file.contains("<<<<<<<"), "{file}");
    assert_eq!(file.matches("echo same").count(), 1, "{file}");
    assert_eq!(file.matches("echo extra").count(), 1, "{file}");
    assert!(!file.contains("echo finished"), "{file}");
}

#[test]
fn one_sided_replacement_is_clean() {
    let (sandbox, output) = updated(&["echo finished"], &["echo theirs"]);
    assert_eq!(
        exit_code(&output),
        0,
        "{}{}",
        stdout_of(&output),
        stderr_of(&output)
    );
    let file = sandbox.read(SETTINGS);
    assert!(
        file.contains("echo theirs") && !file.contains("echo finished"),
        "{file}"
    );
}
