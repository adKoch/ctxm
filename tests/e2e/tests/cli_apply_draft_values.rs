//! `ctxm apply --var` with the draft (REQ-011): the values join the draft's for the plan, its
//! identifier and the lock; `draft.toml` is never written by `apply`.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const RULES: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rules.md"
target = "CLAUDE.md"
render = true
"#;

const DRAFT: &str = ".ctxm/draft/draft.toml";

/// A library with `rules`, whose CLAUDE.md names the team, and a draft holding it.
fn drafted() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rules", RULES);
    sandbox.fragment("rules.md", b"Team: {{ team }}\n");
    sandbox.commit();
    let added = sandbox.run(&["draft", "add", "rules"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    sandbox
}

#[test]
fn a_var_with_the_draft_is_reviewed_written_and_kept_in_the_lock_but_not_in_the_draft() {
    // catches: --var refused without a template, ignored in the plan, or written to draft.toml.
    let sandbox = drafted();
    let draft_before = sandbox.read(DRAFT);

    let reviewed = sandbox.run(&["apply", "--var", "team=wiki", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    assert!(stdout_of(&reviewed).contains("values: team=wiki"));
    assert_eq!(sandbox.read(DRAFT), draft_before);
    let written = sandbox.run(&["apply", "--var", "team=wiki", "--yes", &identifier]);

    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert_eq!(sandbox.read("CLAUDE.md"), "Team: wiki\n");
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("wiki"));
}

#[test]
fn an_identifier_from_another_var_is_refused_and_nothing_is_written() {
    // catches: the --var values missing from the identifier.
    let sandbox = drafted();
    let reviewed = sandbox.run(&["apply", "--var", "team=wiki", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    let before = sandbox.snapshot();

    let output = sandbox.run(&["apply", "--var", "team=docs", "--yes", &identifier]);

    assert_eq!(exit_code(&output), 1);
    assert!(stderr_of(&output).contains("the plan changed since"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_var_is_reviewed_over_the_drafts_value_and_a_dry_run_writes_nothing() {
    // catches: the draft's value winning over --var, or a dry run writing anything.
    let sandbox = drafted();
    let set = sandbox.run(&["draft", "set-var", "team=docs"]);
    assert_eq!(exit_code(&set), 0);
    let before = sandbox.snapshot();

    let reviewed = sandbox.run(&["apply", "--var", "team=wiki", "--dry-run"]);

    assert!(stdout_of(&reviewed).contains("values: team=wiki"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_value_holding_a_comma_or_an_equals_sign_is_quoted_in_the_review() {
    // catches: `team=a, b=c` reading as two values.
    let sandbox = drafted();

    let reviewed = sandbox.run(&["apply", "--var", "team=a, b=c", "--dry-run"]);

    assert!(stdout_of(&reviewed).contains("values: team=\"a, b=c\""));
}
