//! `ctxm update` (TSK-035): local edits kept, template changes brought, conflicts written and
//! reported, and the project left alone when nothing is new.

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::update_sandbox::{applied_rust, next_claude_md, FIRST_RULES, FIRST_STYLE};

const EDITED_RULES: &str = "Be precise and kind.";

#[test]
fn an_update_keeps_a_local_edit_and_brings_the_template_change() {
    let sandbox = applied_rust();
    let edited = sandbox.read("CLAUDE.md").replace(FIRST_RULES, EDITED_RULES);
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    let commit = next_claude_md(&sandbox, FIRST_RULES, "Short lines, plain words.");

    let output = sandbox.answering("y\n", &["update"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let claude = sandbox.read("CLAUDE.md");
    assert!(claude.contains(EDITED_RULES), "{claude}");
    assert!(claude.contains("Short lines, plain words."), "{claude}");
    assert!(sandbox.read(".ctxm/ctxm.lock").contains(&commit));
    let status = stdout_of(&sandbox.run(&["status"]));
    assert!(status.contains("modified   CLAUDE.md"), "{status}");
}

#[test]
fn with_nothing_new_the_update_says_up_to_date_and_writes_nothing() {
    let sandbox = applied_rust();
    let before = sandbox.snapshot();

    let output = sandbox.answering("y\n", &["update"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(
        stdout_of(&output).contains("is up to date"),
        "{}",
        stdout_of(&output)
    );
    assert!(!stderr_of(&output).contains("Apply?"));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_conflict_is_written_marked_and_reported_with_exit_code_2() {
    let sandbox = applied_rust();
    let edited = sandbox.read("CLAUDE.md").replace(FIRST_RULES, EDITED_RULES);
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    next_claude_md(&sandbox, "Be exact.", FIRST_STYLE);

    let output = sandbox.answering("y\n", &["update"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    let claude = sandbox.read("CLAUDE.md");
    for side in ["<<<<<<< ours", EDITED_RULES, "Be exact.", ">>>>>>> theirs"] {
        assert!(claude.contains(side), "{side} in:\n{claude}");
    }
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains("CLAUDE.md (markdown-merge, CONFLICT)"),
        "{stdout}"
    );
    assert!(
        stdout.contains("1 file left with conflicts: CLAUDE.md."),
        "{stdout}"
    );
}

#[test]
fn porcelain_names_the_conflicted_file_and_the_written_pin() {
    let sandbox = applied_rust();
    let edited = sandbox.read("CLAUDE.md").replace(FIRST_RULES, EDITED_RULES);
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    let commit = next_claude_md(&sandbox, "Be exact.", FIRST_STYLE);

    let output = sandbox.answering("y\n", &["--porcelain", "update"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(
        lines[1].starts_with(&format!("plan\trust\tlocal\t{commit}\t")),
        "{stdout}"
    );
    assert!(lines.contains(&"change\tCLAUDE.md\tmodify\tmarkdown-merge\tplain"));
    assert!(lines.contains(&"conflict\tCLAUDE.md"), "{stdout}");
    assert_eq!(
        lines.last(),
        Some(&format!("applied\trust\tlocal\t{commit}").as_str())
    );
}

#[test]
fn up_to_date_in_porcelain_is_one_record() {
    let sandbox = applied_rust();
    let head = sandbox.library.head();

    let output = sandbox.run(&["--porcelain", "update"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = format!("up-to-date\trust\tlocal\t{head}");
    assert_eq!(stdout_of(&output).lines().last(), Some(expected.as_str()));
}
