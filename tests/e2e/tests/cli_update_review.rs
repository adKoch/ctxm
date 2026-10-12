//! `ctxm update` (TSK-035): the apply's review, question, dry run and `--yes`, with dropped and
//! kept files and `--var`.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::update_sandbox::{applied_rust, next_claude_md, FIRST_RULES, WITHOUT_OLD};

/// A newer commit that changes the script and drops `old.md`.
fn script_changed_and_old_dropped() -> ApplySandbox {
    let sandbox = applied_rust();
    sandbox.template("rust", WITHOUT_OLD);
    sandbox.executable_fragment("rust/check.sh", b"#!/bin/sh\ncargo clippy\n");
    sandbox.commit();
    sandbox
}

#[test]
fn a_dry_run_reviews_marks_and_writes_nothing_then_yes_writes_that_plan() {
    let sandbox = script_changed_and_old_dropped();
    let before = sandbox.snapshot();
    let dry_run = sandbox.run(&["update", "--dry-run"]);
    assert_eq!(exit_code(&dry_run), 0, "{}", stderr_of(&dry_run));
    assert_eq!(sandbox.snapshot(), before);
    let review = stdout_of(&dry_run);
    for line in [
        "modify     check.sh (",
        "!! CAN RUN CODE",
        "drop       old.md (",
        "removed (ctxm created it)",
        "1 change can run code (marked !!).",
        "Dry run: nothing was written.",
    ] {
        assert!(review.contains(line), "{line} in:\n{review}");
    }
    let identifier = identifier_of(&dry_run);
    let output = sandbox.run(&["update", "--yes", &identifier]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(!stderr_of(&output).contains("Apply?"));
    assert_eq!(sandbox.read("check.sh"), "#!/bin/sh\ncargo clippy\n");
    assert!(!sandbox.project().join("old.md").exists());
}

#[test]
fn a_file_edited_here_that_the_template_dropped_is_kept_and_listed() {
    let sandbox = script_changed_and_old_dropped();
    sandbox.project_file("old.md", b"# Old\n\nMine now.\n");
    let output = sandbox.answering("y\n", &["update"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let review = stdout_of(&output);
    assert!(review.contains("keep       old.md ("), "{review}");
    assert!(review.contains("kept as it is"), "{review}");
    assert_eq!(sandbox.read("old.md"), "# Old\n\nMine now.\n");
}

#[test]
fn d_shows_the_diff_and_any_other_answer_aborts_with_nothing_written() {
    let sandbox = script_changed_and_old_dropped();
    let before = sandbox.snapshot();
    let output = sandbox.answering("d\nn\n", &["update"]);
    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    for line in [
        "+++ b/check.sh",
        "+cargo clippy",
        "--- a/old.md",
        "+++ /dev/null",
    ] {
        assert!(stdout.contains(line), "{line} in:\n{stdout}");
    }
    assert!(stderr_of(&output).contains("Aborted: nothing was written."));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn the_end_of_the_input_aborts_with_exit_code_3() {
    let sandbox = script_changed_and_old_dropped();
    let before = sandbox.snapshot();
    let output = sandbox.run(&["update"]);
    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("Apply? [y/N/d=show diff]"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn yes_with_another_identifier_is_refused_and_nothing_is_written() {
    let sandbox = script_changed_and_old_dropped();
    let before = sandbox.snapshot();
    let output = sandbox.run(&["update", "--yes", "0123"]);
    assert_eq!(exit_code(&output), 1, "{}", stdout_of(&output));
    assert!(stderr_of(&output).contains("`ctxm update --dry-run`"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_var_overrides_the_project_value_and_is_kept() {
    let sandbox = applied_rust();
    next_claude_md(
        &sandbox,
        FIRST_RULES,
        "Short lines for team {{ team }}, always.",
    );
    let output = sandbox.answering("y\n", &["update", "--var", "team=web"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let claude = sandbox.read("CLAUDE.md");
    assert!(
        claude.contains("Short lines for team web, always."),
        "{claude}"
    );
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("web"));
}
