//! `ctxm draft set-var` and `remove-var` (REQ-011): a value set on the draft is shown, rendered
//! where the template's default was, and kept in the lock by applying the draft; a refused step
//! exits 1 and writes nothing.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const RULES: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rules.md"
target = "CLAUDE.md"
render = true
"#;

/// A library with `rules`, whose CLAUDE.md names the team, and a draft holding it.
fn drafted() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rules", RULES);
    sandbox.fragment("rules.md", b"Team: {{ team }}\n");
    sandbox.commit();
    ok(&sandbox, &["draft", "add", "rules"]);
    sandbox
}

/// Runs `ctxm` in the project; it must exit 0. Returns stdout.
fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// Runs `ctxm` in the project: it must exit 1, change nothing, and say `reason`.
fn refused(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let before = sandbox.snapshot();

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    let stderr = stderr_of(&output);
    assert!(stderr.contains(reason), "{stderr}");
    assert!(stderr.contains("nothing was written"), "{stderr}");
    assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
}

#[test]
fn a_value_set_on_the_draft_is_shown_rendered_and_kept_in_the_lock() {
    // catches: set-var storing nothing, draft show ignoring the draft's values, or applying the
    // draft dropping them from the lock.
    let sandbox = drafted();

    let set = ok(&sandbox, &["draft", "set-var", "team=wiki"]);
    let shown = ok(&sandbox, &["draft", "show", "CLAUDE.md"]);
    let reviewed = sandbox.run(&["apply", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    ok(&sandbox, &["apply", "--yes", &identifier]);

    assert!(set.contains("  values: team=wiki"), "{set}");
    assert!(shown.contains("Team: wiki"), "{shown}");
    assert_eq!(sandbox.read("CLAUDE.md"), "Team: wiki\n");
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("wiki"));
}

#[test]
fn a_value_set_again_replaces_and_removing_it_brings_the_default_back() {
    // catches: set-var adding a second value instead of replacing, or remove-var leaving it.
    let sandbox = drafted();
    ok(&sandbox, &["draft", "set-var", "team=wiki"]);
    ok(&sandbox, &["draft", "set-var", "team=docs"]);

    let removed = ok(&sandbox, &["draft", "remove-var", "team"]);
    let shown = ok(&sandbox, &["draft", "show", "CLAUDE.md"]);

    assert!(!removed.contains("values:"), "{removed}");
    assert!(shown.contains("Team: core"), "{shown}");
}

#[test]
fn the_porcelain_gives_a_draft_value_record_per_value_with_text_escaped() {
    let sandbox = drafted();

    let set = ok(&sandbox, &["--porcelain", "draft", "set-var", "team=a\tb"]);

    assert!(set.contains("draft-value\tteam\ta\\tb\n"), "{set}");
}

#[test]
fn a_name_no_template_could_reach_is_refused() {
    let sandbox = drafted();

    refused(&sandbox, &["draft", "set-var", "bad-name=x"], "`bad-name`");
}

#[test]
fn a_value_without_an_equals_sign_is_refused_by_the_parser() {
    let sandbox = drafted();
    let before = sandbox.snapshot();

    let output = sandbox.run(&["draft", "set-var", "team"]);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("expected NAME=VALUE"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn removing_a_value_the_draft_does_not_hold_is_refused() {
    let sandbox = drafted();

    refused(
        &sandbox,
        &["draft", "remove-var", "team"],
        "the draft holds no value for `team`",
    );
}

#[test]
fn removing_a_value_with_no_draft_is_refused_and_starts_none() {
    let sandbox = ApplySandbox::empty();
    sandbox.commit();

    refused(&sandbox, &["draft", "remove-var", "team"], "no value");

    assert!(!sandbox.project().join(".ctxm").exists());
}
