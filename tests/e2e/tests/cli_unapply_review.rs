//! `ctxm unapply` (TSK-036) reviewed as an apply: code-running marks, kept files and their
//! reason, the dry run and `--yes`, `d`, and every answer but `y` writing nothing.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::{
    applied_team, edit_template_part, registry, ORIGINAL_CLAUDE_MD, ORIGINAL_RUN_SH,
};

/// `CLAUDE.md` edited inside the template's section, so it cannot be given back cleanly.
fn with_a_conflicting_edit() -> ApplySandbox {
    let sandbox = applied_team();
    edit_template_part(&sandbox);
    sandbox
}

#[test]
fn a_dry_run_marks_code_and_kept_files_and_writes_nothing() {
    let sandbox = with_a_conflicting_edit();
    let before = sandbox.snapshot();

    let output = sandbox.run(&["unapply", "--dry-run"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.snapshot(), before);
    let review = stdout_of(&output);
    for line in [
        "keep       CLAUDE.md (markdown-merge)",
        "kept as it is: your edits conflict with removing the template's part; its original \
         stays in .ctxm/",
        "restore    run.sh (replace, EXECUTABLE)",
        "!! CAN RUN CODE",
        "remove     notes.md (markdown-merge)",
        "1 change can run code (marked !!).",
        "Dry run: nothing was written.",
    ] {
        assert!(review.contains(line), "{line} in:\n{review}");
    }
}

#[test]
fn yes_writes_the_dry_runs_plan_and_says_how_to_finish_the_kept_file() {
    let sandbox = with_a_conflicting_edit();
    let identifier = identifier_of(&sandbox.run(&["unapply", "--dry-run"]));
    let edited = sandbox.read("CLAUDE.md");

    let output = sandbox.run(&["unapply", "--yes", &identifier]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(!stderr_of(&output).contains("Apply?"));
    assert_eq!(sandbox.read("run.sh"), ORIGINAL_RUN_SH);
    assert_eq!(sandbox.read("CLAUDE.md"), edited);
    assert!(sandbox.project().join(".ctxm/base/CLAUDE.md").exists());
    assert!(registry(&sandbox).contains("team"));
    let stdout = stdout_of(&output);
    for line in [
        "Unapplied 2 files; template team still manages 1 file.",
        "1 file kept with the original in .ctxm/: CLAUDE.md.",
        "`ctxm unapply --take-original <file>`",
    ] {
        assert!(stdout.contains(line), "{line} in:\n{stdout}");
    }
}

#[test]
fn following_the_hint_for_the_kept_file_leaves_nothing_of_ctxm() {
    let sandbox = with_a_conflicting_edit();
    let first = sandbox.answering("y\n", &["unapply"]);
    assert_eq!(exit_code(&first), 0, "{}", stderr_of(&first));

    let taken = sandbox.answering("y\n", &["unapply", "--take-original", "CLAUDE.md"]);

    assert_eq!(exit_code(&taken), 0, "{}", stderr_of(&taken));
    assert_eq!(sandbox.read("CLAUDE.md"), ORIGINAL_CLAUDE_MD);
    assert!(!sandbox.project().join(".ctxm").exists());
    assert!(!registry(&sandbox).contains("team"));
    let stdout = stdout_of(&taken);
    assert!(
        stdout.contains("Unapplied template team: nothing of ctxm is left in the project."),
        "{stdout}"
    );
}

#[test]
fn a_changed_project_refuses_the_identifier_and_writes_nothing() {
    let sandbox = applied_team();
    let identifier = identifier_of(&sandbox.run(&["unapply", "--dry-run"]));
    edit_template_part(&sandbox);
    let before = sandbox.snapshot();

    let output = sandbox.run(&["unapply", "--yes", &identifier]);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("`ctxm unapply --dry-run`"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn d_shows_the_diff_and_any_other_answer_aborts_with_nothing_written() {
    let sandbox = applied_team();
    let before = sandbox.snapshot();

    let output = sandbox.answering("d\nn\n", &["unapply"]);

    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    for line in ["--- a/notes.md", "+++ /dev/null", "-cargo build", "+make"] {
        assert!(stdout.contains(line), "{line} in:\n{stdout}");
    }
    assert!(stderr_of(&output).contains("Aborted: nothing was written."));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn the_end_of_the_input_aborts_with_exit_code_3() {
    let sandbox = applied_team();
    let before = sandbox.snapshot();

    let output = sandbox.run(&["unapply"]);

    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("Apply? [y/N/d=show diff]"));
    assert_eq!(sandbox.snapshot(), before);
    assert!(registry(&sandbox).contains("team"));
}
