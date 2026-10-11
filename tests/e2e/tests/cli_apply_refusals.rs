//! `ctxm apply` (TSK-031): dry runs, `--yes <identifier>`, and applies that are refused. Nothing
//! is written on any of these paths.

#[path = "cli_apply_support.rs"]
mod apply_support;

use apply_support::{exit_code, identifier_of, stderr_of, stdout_of, ApplySandbox};

const TEMPLATE: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rules.md"
target = "CLAUDE.md"
render = true
"#;

/// A library with templates `rules` and `other`, and an empty project.
fn rules_library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rules", TEMPLATE);
    sandbox.template("other", TEMPLATE);
    sandbox.fragment("rules.md", b"## Rules\n\nTeam {{ team }}.\n");
    sandbox.commit();
    sandbox
}

#[test]
fn a_dry_run_writes_nothing_and_yes_with_its_identifier_writes_without_asking() {
    let sandbox = rules_library();
    let dry_run = sandbox.run(&["apply", "rules", "--var", "team=web", "--dry-run"]);
    assert_eq!(exit_code(&dry_run), 0, "{}", stderr_of(&dry_run));
    assert!(sandbox.snapshot().is_empty());
    let identifier = identifier_of(&dry_run);
    let arguments = ["apply", "rules", "--var", "team=web", "--yes", &identifier];
    let output = sandbox.run(&arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(!stderr_of(&output).contains("Apply?"));
    assert_eq!(sandbox.read("CLAUDE.md"), "## Rules\n\nTeam web.\n");
}

/// Runs a dry run with `team=core`, lets `change` alter something, then runs `--yes` with the
/// dry run's identifier and `values`.
fn yes_after(sandbox: &ApplySandbox, change: impl Fn(&ApplySandbox), values: &str) {
    let dry_run = sandbox.run(&["apply", "rules", "--var", "team=core", "--dry-run"]);
    let identifier = identifier_of(&dry_run);
    change(sandbox);
    let before = sandbox.snapshot();
    let output = sandbox.run(&["apply", "rules", "--var", values, "--yes", &identifier]);
    assert_eq!(exit_code(&output), 1, "{}", stdout_of(&output));
    assert!(stderr_of(&output).contains("nothing was written"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn yes_is_refused_when_the_library_changed_since_the_dry_run() {
    let sandbox = rules_library();
    let edit_library = |sandbox: &ApplySandbox| {
        sandbox.fragment("rules.md", b"## Rules\n\nChanged.\n");
        sandbox.commit();
    };
    yes_after(&sandbox, edit_library, "team=core");
}

#[test]
fn yes_is_refused_when_a_project_file_changed_since_the_dry_run() {
    let sandbox = rules_library();
    let edit_project = |sandbox: &ApplySandbox| sandbox.project_file("CLAUDE.md", b"# Mine\n");
    yes_after(&sandbox, edit_project, "team=core");
}

#[test]
fn yes_is_refused_when_a_value_changed_since_the_dry_run() {
    let sandbox = rules_library();
    yes_after(&sandbox, |_| {}, "team=web");
}

#[test]
fn an_applied_template_points_to_update_and_another_one_is_refused() {
    let sandbox = rules_library();
    let first = sandbox.answering("y\n", &["apply", "rules"]);
    assert_eq!(exit_code(&first), 0, "{}", stderr_of(&first));
    let before = sandbox.snapshot();
    let again = sandbox.answering("y\n", &["apply", "rules"]);
    assert_eq!(exit_code(&again), 1);
    assert!(
        stderr_of(&again).contains("`ctxm update`"),
        "{}",
        stderr_of(&again)
    );
    let other = sandbox.answering("y\n", &["apply", "other"]);
    assert_eq!(exit_code(&other), 1);
    assert!(stderr_of(&other).contains("template `rules` applied"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn an_invalid_variable_name_is_named_and_nothing_is_written() {
    let sandbox = rules_library();
    let output = sandbox.answering("y\n", &["apply", "rules", "--var", "bad-name=x"]);
    assert_eq!(exit_code(&output), 1);
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("error: project value `bad-name` is refused"),
        "{stderr}"
    );
    assert!(stdout_of(&output).is_empty());
    assert!(sandbox.snapshot().is_empty());
}
