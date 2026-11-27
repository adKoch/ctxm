//! `ctxm apply --var` with the draft (REQ-011 §2): the values join the draft's for the plan, its
//! identifier and the lock, a `--var` winning over the draft's value; `draft.toml` is never
//! written by `apply`. One concept per test.

use ctxm_e2e::apply_sandbox::identifier_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::draft_sandbox::{drafted_rules, DRAFT_FILE, LOCK_FILE};
use ctxm_e2e::expected_runs::{ok, refused};

/// `apply --var team=wiki`: the run most tests here review, decline or write.
const WIKI: [&str; 3] = ["apply", "--var", "team=wiki"];

fn with<'a>(arguments: &[&'a str], more: &[&'a str]) -> Vec<&'a str> {
    [arguments, more].concat()
}

#[test]
fn a_var_with_the_draft_is_shown_on_the_reviews_values_line() {
    // catches: --var refused without a template, or left out of the review; the values line
    // indented like a file's note.
    let sandbox = drafted_rules();

    let reviewed = ok(&sandbox, &with(&WIKI, &["--dry-run"]));

    assert!(reviewed.contains("\nvalues: team=wiki\n"), "{reviewed}");
}

#[test]
fn a_var_with_the_draft_is_written_into_the_file() {
    // catches: --var shown in the review and ignored by the plan that is written.
    let sandbox = drafted_rules();
    let identifier = identifier_of(&sandbox.run(&with(&WIKI, &["--dry-run"])));

    ok(&sandbox, &with(&WIKI, &["--yes", &identifier]));

    assert_eq!(sandbox.read("CLAUDE.md"), "Team: wiki\n");
}

#[test]
fn a_var_with_the_draft_is_kept_in_the_lock_under_its_name() {
    // catches: the lock dropping a value given with the apply, so the next update renders the
    // template's default again.
    let sandbox = drafted_rules();
    let identifier = identifier_of(&sandbox.run(&with(&WIKI, &["--dry-run"])));

    ok(&sandbox, &with(&WIKI, &["--yes", &identifier]));

    let lock = sandbox.read(LOCK_FILE);
    assert!(lock.contains("[values]\nteam = \"wiki\"\n"), "{lock}");
}

#[test]
fn a_dry_run_with_a_var_writes_nothing() {
    // catches: a dry run writing the value into draft.toml, or anything else.
    let sandbox = drafted_rules();
    let before = sandbox.snapshot();

    ok(&sandbox, &with(&WIKI, &["--dry-run"]));

    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_no_with_a_var_leaves_the_draft_file_byte_identical() {
    // catches: the value saved to draft.toml before the question is answered.
    let sandbox = drafted_rules();
    let draft_before = sandbox.read(DRAFT_FILE);

    let declined = sandbox.answering("n\n", &WIKI);

    assert_eq!(exit_code(&declined), 3, "{}", stderr_of(&declined));
    assert_eq!(sandbox.read(DRAFT_FILE), draft_before);
}

#[test]
fn a_var_wins_over_the_drafts_value() {
    // catches: the draft's value winning over --var.
    let sandbox = drafted_rules();
    ok(&sandbox, &["draft", "set-var", "team=docs"]);

    let reviewed = ok(&sandbox, &with(&WIKI, &["--dry-run"]));

    assert!(reviewed.contains("\nvalues: team=wiki\n"), "{reviewed}");
}

#[test]
fn the_later_of_two_vars_of_one_name_wins() {
    // catches: the first --var of a name winning, or both shown.
    let sandbox = drafted_rules();

    let reviewed = ok(&sandbox, &with(&WIKI, &["--var", "team=docs", "--dry-run"]));

    assert!(reviewed.contains("\nvalues: team=docs\n"), "{reviewed}");
}

#[test]
fn the_porcelain_review_carries_a_var_in_a_draft_value_record() {
    // catches: scripts not seeing a value given with --var, which the draft does not hold.
    let sandbox = drafted_rules();

    let records = ok(
        &sandbox,
        &with(&["--porcelain"], &with(&WIKI, &["--dry-run"])),
    );

    assert!(records.contains("\ndraft-value\tteam\twiki\n"), "{records}");
}

#[test]
fn an_identifier_from_another_var_is_refused_and_nothing_is_written() {
    // catches: the --var values missing from the identifier.
    let sandbox = drafted_rules();
    let identifier = identifier_of(&sandbox.run(&with(&WIKI, &["--dry-run"])));

    let other = ["apply", "--var", "team=docs", "--yes", &identifier];
    let message = refused(&sandbox, &other);

    assert!(message.contains("the plan changed since"), "{message}");
}

#[test]
fn an_identifier_is_refused_after_the_draft_changed() {
    // catches: the draft's own values missing from the identifier of an apply with --var.
    let sandbox = drafted_rules();
    let identifier = identifier_of(&sandbox.run(&with(&WIKI, &["--dry-run"])));
    ok(&sandbox, &["draft", "set-var", "other=1"]);

    let message = refused(&sandbox, &with(&WIKI, &["--yes", &identifier]));

    assert!(message.contains("the plan changed since"), "{message}");
}

#[test]
fn the_refusal_of_an_identifier_names_the_var_values_and_its_advice_keeps_them() {
    // catches: advice to run `apply --dry-run` without the --var, which shows another plan.
    let sandbox = drafted_rules();

    let message = refused(&sandbox, &with(&WIKI, &["--yes", "0123"]));

    assert!(
        message.contains("the `--var` values team=wiki"),
        "{message}"
    );
    assert!(message.contains("again with the same `--var`"), "{message}");
}

#[test]
fn a_var_name_no_template_could_reach_is_refused_naming_the_option() {
    // catches: an invalid --var name planned, written, or blamed on the draft, which holds none.
    let sandbox = drafted_rules();

    let message = refused(&sandbox, &["apply", "--var", "bad-name=x"]);

    assert!(message.contains("`--var bad-name` is refused"), "{message}");
    assert!(message.contains("nothing was written"), "{message}");
}

#[test]
fn a_value_holding_a_comma_or_an_equals_sign_is_quoted_in_the_review() {
    // catches: `team=a, b=c` reading as two values.
    let sandbox = drafted_rules();

    let reviewed = sandbox.run(&["apply", "--var", "team=a, b=c", "--dry-run"]);

    assert!(stdout_of(&reviewed).contains("values: team=\"a, b=c\""));
}

#[test]
fn a_value_starting_or_ending_with_a_space_is_quoted_in_the_review() {
    // catches: a leading or trailing space of a value invisible in the review.
    let sandbox = drafted_rules();

    let reviewed = ok(&sandbox, &["apply", "--var", "team= wiki ", "--dry-run"]);

    assert!(reviewed.contains("values: team=\" wiki \"\n"), "{reviewed}");
}
