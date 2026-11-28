//! `ctxm apply` (TSK-031): the review, the question, and the write of files and history.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const THREE_FRAGMENTS: &str = r#"[[entry]]
fragment = "claude/rules.md"
target = "CLAUDE.md"

[[entry]]
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "rust/rustfmt.toml"
target = "rustfmt.toml"
"#;

const CODE_RUNNING: &str = r#"[[entry]]
fragment = "tools/check.sh"
target = "check.sh"

[[entry]]
fragment = "claude/settings.json"
target = ".claude/settings.json"

[[entry]]
fragment = "claude/rules.md"
target = "CLAUDE.md"
"#;

const QUESTION: &str = "Apply? [y/N/d=show diff]";

/// A library with template `rust` (three fragments) and a project with its own CLAUDE.md.
fn rust_and_a_claude_md() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", THREE_FRAGMENTS);
    sandbox.fragment("claude/rules.md", b"## Rules\n\nBe precise.\n");
    sandbox.fragment("rust/CLAUDE.md", b"## Rust\n\nUse clippy.\n");
    sandbox.fragment("rust/rustfmt.toml", b"max_width = 100\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Project\n\n## Own notes\n\nKeep these.\n");
    sandbox
}

/// A library with template `tools`: an executable script, Claude settings and a CLAUDE.md.
fn code_running_template() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("tools", CODE_RUNNING);
    sandbox.executable_fragment("tools/check.sh", b"#!/bin/sh\necho checking\n");
    sandbox.fragment("claude/settings.json", b"{\"hooks\": {}}\n");
    sandbox.fragment("claude/rules.md", b"## Rules\n\nBe precise.\n");
    sandbox.commit();
    sandbox
}

#[test]
fn three_fragments_merge_into_an_existing_claude_md_and_the_history_records_the_commit() {
    let sandbox = rust_and_a_claude_md();
    let output = sandbox.answering("y\n", &["apply", "rust"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let claude = sandbox.read("CLAUDE.md");
    for section in ["## Own notes", "Keep these.", "## Rules", "## Rust"] {
        assert!(claude.contains(section), "{section} in:\n{claude}");
    }
    assert_eq!(sandbox.read("rustfmt.toml"), "max_width = 100\n");
    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert!(lock.contains(&sandbox.library.head()), "{lock}");
    let status = sandbox.run(&["status"]);
    assert_eq!(exit_code(&status), 0, "{}", stderr_of(&status));
    let states: Vec<String> = stdout_of(&status)
        .lines()
        .skip(2) // the template line and its never-released warning
        .map(str::to_string)
        .collect();
    assert_eq!(states, ["unchanged  CLAUDE.md", "unchanged  rustfmt.toml"]);
}

#[test]
fn the_review_lists_every_file_and_marks_each_change_that_can_run_code() {
    let sandbox = code_running_template();
    let output = sandbox.answering("n\n", &["apply", "tools"]);
    let review = stdout_of(&output);
    assert!(
        review.contains("create     check.sh (replace, EXECUTABLE)"),
        "{review}"
    );
    assert!(
        review.contains("create     .claude/settings.json (json-merge)"),
        "{review}"
    );
    assert!(
        review.contains("create     CLAUDE.md (markdown-merge)"),
        "{review}"
    );
    assert_eq!(review.matches("!! CAN RUN CODE").count(), 2, "{review}");
    assert!(
        review.contains("executable file; script (starts with #!)"),
        "{review}"
    );
    assert!(
        review.contains("2 changes can run code (marked !!)."),
        "{review}"
    );
    assert!(
        stderr_of(&output).contains(QUESTION),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(exit_code(&output), 3);
}

#[test]
fn enter_no_another_answer_or_the_end_of_input_write_nothing_and_exit_3() {
    let sandbox = code_running_template();
    for answers in ["\n", "n\n", "N\n", "sure\n", ""] {
        let output = sandbox.answering(answers, &["apply", "tools"]);
        assert_eq!(exit_code(&output), 3, "answer {answers:?}");
        assert!(stderr_of(&output).contains("nothing was written"));
        assert!(sandbox.snapshot().is_empty(), "answer {answers:?} wrote");
    }
}

#[test]
fn d_shows_the_diff_and_asks_again() {
    let sandbox = rust_and_a_claude_md();
    let output = sandbox.answering("d\nn\n", &["apply", "rust"]);
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains("--- a/CLAUDE.md\n+++ b/CLAUDE.md\n"),
        "{stdout}"
    );
    assert!(stdout.contains("+## Rules\n"), "{stdout}");
    assert!(
        stdout.contains("--- /dev/null\n+++ b/rustfmt.toml\n"),
        "{stdout}"
    );
    assert_eq!(stderr_of(&output).matches(QUESTION).count(), 2);
    assert_eq!(exit_code(&output), 3);
    assert_eq!(sandbox.snapshot().len(), 1, "only the user's CLAUDE.md");
}

#[test]
fn a_template_that_would_manage_nothing_says_so_and_is_still_recorded() {
    let sandbox = ApplySandbox::empty();
    let template =
        "[[entry]]\nfragment = \"a.md\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"skip-if-exists\"\n";
    sandbox.template("quiet", template);
    sandbox.fragment("a.md", b"## A\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Mine\n");
    let output = sandbox.answering("y\n", &["apply", "quiet"]);
    let stdout = stdout_of(&output);
    let notice = stdout.find("No file will be managed; the template is still recorded");
    assert!(notice.is_some(), "{stdout}");
    assert!(
        stdout.contains("skip       CLAUDE.md (not managed)"),
        "{stdout}"
    );
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), "# Mine\n");
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("quiet"));
}

#[test]
fn the_porcelain_review_has_plan_change_and_mark_records() {
    let sandbox = code_running_template();
    let output = sandbox.run(&["--porcelain", "apply", "tools", "--dry-run"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let lines: Vec<&str> = stdout.lines().skip(1).collect();
    let plan = format!("plan\ttools\tlocal\t{}\t", sandbox.library.head());
    assert!(
        lines[0].starts_with(&plan) && lines[0].ends_with("\t2"),
        "{stdout}"
    );
    let expected = [
        "change\tcheck.sh\tcreate\treplace\texecutable",
        "mark\tcheck.sh\texecutable",
        "mark\tcheck.sh\tscript",
        "change\t.claude/settings.json\tcreate\tjson-merge\tplain",
        "mark\t.claude/settings.json\tclaude-settings",
        "change\tCLAUDE.md\tcreate\tmarkdown-merge\tplain",
    ];
    assert_eq!(lines[1..], expected);
    assert!(sandbox.snapshot().is_empty());
}
