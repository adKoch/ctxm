//! `ctxm template add <name> <folder>` (TSK-109, REQ-005 §2.3): every file of the folder in one
//! library commit, each at its path in the folder with its format's merge type; a refusal of any
//! file leaves the library as it was.

use std::os::unix::fs::{symlink, PermissionsExt};

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// A library with the empty template `base`, and the folder `kit` of the project.
fn sandbox() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", "");
    sandbox.commit();
    sandbox.project_file("kit/CLAUDE.md", b"# Notes\n");
    sandbox.project_file("kit/.claude/settings.json", b"{}\n");
    sandbox.project_file("kit/.claude/agents/worker.md", b"# Worker\n");
    sandbox.project_file("kit/scripts/check.sh", b"#!/bin/sh\nexit 0\n");
    sandbox
}

fn succeeded(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// Runs the command and checks it is refused naming `reason`, leaving the library as it was.
fn assert_refused(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let head = sandbox.library.head();
    let files = sandbox.library.working_tree_files();
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    let stderr = stderr_of(&output);
    assert!(stderr.contains(reason), "{arguments:?}: {stderr}");
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.working_tree_files(), files);
    assert!(sandbox.library.status_lines().is_empty());
}

#[test]
fn a_folder_is_added_in_one_commit_each_file_at_its_path_with_its_format_merge_type() {
    let sandbox = sandbox();
    let added = succeeded(&sandbox, &["template", "add", "base", "kit"]);
    assert_eq!(sandbox.library.commit_count(), 2);
    assert!(sandbox.library.status_lines().is_empty());
    let check = "scripts/check.sh (replace) from base/scripts/check.sh\n           !! CAN RUN CODE";
    assert!(added.contains(check), "{added}");
    let shown = succeeded(&sandbox, &["show", "base"]);
    let expected = [
        "base/.claude/agents/worker.md -> .claude/agents/worker.md (markdown-merge)",
        "base/.claude/settings.json -> .claude/settings.json (json-merge)",
        "base/CLAUDE.md -> CLAUDE.md (markdown-merge)",
        "base/scripts/check.sh -> scripts/check.sh (replace)",
    ];
    for entry in expected {
        assert!(shown.contains(entry), "{entry}: {shown}");
    }
}

#[test]
fn the_merge_type_given_goes_to_the_files_without_a_format_default() {
    let sandbox = sandbox();
    let options = ["--merge-type", "skip-if-exists", "--porcelain"];
    let added = succeeded(
        &sandbox,
        &[&["template", "add", "base", "kit"][..], &options].concat(),
    );
    let head = sandbox.library.head();
    let records: Vec<&str> = added.lines().skip(1).collect();
    let stored = format!("stored\tbase\tchanged\t{head}");
    let expected = [
        "added\tbase/.claude/agents/worker.md\t.claude/agents/worker.md\tmarkdown-merge\tplain\tplain",
        "added\tbase/.claude/settings.json\t.claude/settings.json\tjson-merge\tplain\tplain",
        "mark\t.claude/settings.json\tclaude-settings",
        "added\tbase/CLAUDE.md\tCLAUDE.md\tmarkdown-merge\tplain\tplain",
        "added\tbase/scripts/check.sh\tscripts/check.sh\tskip-if-exists\tplain\tplain",
        "mark\tscripts/check.sh\tscript",
        &stored,
    ];
    assert_eq!(records, expected);
}

#[test]
fn an_executable_file_of_the_folder_is_stored_executable() {
    let sandbox = sandbox();
    let script = sandbox.project().join("kit/scripts/check.sh");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let added = succeeded(&sandbox, &["template", "add", "base", "kit"]);
    assert!(
        added.contains("(replace, EXECUTABLE) from base/scripts/check.sh"),
        "{added}"
    );
    let stored = sandbox
        .library
        .path()
        .join("local/fragments/base/scripts/check.sh");
    let mode = std::fs::metadata(stored).unwrap().permissions().mode();
    assert_ne!(mode & 0o111, 0);
}

#[test]
fn a_file_the_template_already_has_refuses_the_whole_folder() {
    let sandbox = sandbox();
    sandbox.template(
        "base",
        "[[entry]]\nfragment = \"base/CLAUDE.md\"\ntarget = \"OTHER.md\"\n",
    );
    sandbox.fragment("base/CLAUDE.md", b"# Notes\n");
    sandbox.commit();
    let arguments = ["template", "add", "base", "kit"];
    assert_refused(
        &sandbox,
        &arguments,
        "already has the fragment `base/CLAUDE.md`",
    );
}

#[test]
fn a_path_the_rules_refuse_refuses_the_whole_folder() {
    let sandbox = sandbox();
    sandbox.project_file("kit/.git/hooks/pre-commit", b"#!/bin/sh\n");
    let arguments = ["template", "add", "base", "kit"];
    assert_refused(&sandbox, &arguments, ".git/hooks/pre-commit");
}

#[test]
fn a_symbolic_link_refuses_the_whole_folder() {
    let sandbox = sandbox();
    let arguments = ["template", "add", "base", "kit"];
    symlink("CLAUDE.md", sandbox.project().join("kit/AGENTS.md")).unwrap();
    assert_refused(&sandbox, &arguments, "AGENTS.md\" is a symbolic link");
}
