//! `ctxm template new` and `ctxm template add` (TSK-083, REQ-004 §3.1): each step is one library
//! commit, the other commands use the result, and a file that can run code is marked.

use std::os::unix::fs::PermissionsExt;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// A library with one commit and a project holding the files the tests add.
fn sandbox() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", "");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Notes\n");
    sandbox.project_file("check.sh", b"#!/bin/sh\nexit 0\n");
    sandbox
}

fn succeeded(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

fn new_notes(sandbox: &ApplySandbox) -> String {
    succeeded(
        sandbox,
        &["template", "new", "notes", "--description", "Notes"],
    )
}

const ADD_CLAUDE_MD: [&str; 8] = [
    "template",
    "add",
    "notes",
    "CLAUDE.md",
    "--target",
    "CLAUDE.md",
    "--merge-type",
    "markdown-merge",
];

#[test]
fn new_and_add_are_one_commit_each_and_templates_show_and_apply_use_them() {
    let sandbox = sandbox();
    let created = new_notes(&sandbox);
    assert_eq!(sandbox.library.commit_count(), 2);
    assert!(
        created.contains("Created template notes at commit"),
        "{created}"
    );
    let added = succeeded(&sandbox, &ADD_CLAUDE_MD);
    assert_eq!(sandbox.library.commit_count(), 3);
    assert!(added.contains("add        CLAUDE.md (markdown-merge) from notes/CLAUDE.md"));
    assert!(added.contains(&format!("at commit {}.", sandbox.library.head())));
    assert!(sandbox.library.status_lines().is_empty());
    assert!(succeeded(&sandbox, &["templates"]).contains("notes"));
    let shown = succeeded(&sandbox, &["show", "notes"]);
    assert!(shown.contains("notes/CLAUDE.md -> CLAUDE.md (markdown-merge) from notes"));
    let applied = sandbox.answering("y\n", &["apply", "notes"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    assert_eq!(sandbox.read("CLAUDE.md"), "# Notes\n");
}

/// Nothing in it, no description either: still one commit holding its `template.toml` (TSK-091).
#[test]
fn a_new_template_without_a_description_is_created() {
    let sandbox = sandbox();
    let created = succeeded(&sandbox, &["template", "new", "empty"]);
    let head = sandbox.library.head();
    let expected = format!("Created template empty at commit {head}.");
    assert!(created.contains(&expected), "{created}");
    assert_eq!(sandbox.library.commit_count(), 2);
    let manifest = sandbox
        .library
        .path()
        .join("local/templates/empty/template.toml");
    assert_eq!(std::fs::read(manifest).unwrap(), b"");
    assert!(sandbox.library.status_lines().is_empty());
    assert!(succeeded(&sandbox, &["templates"]).contains("empty"));
}

#[test]
fn a_file_added_with_a_code_running_target_is_marked_as_apply_marks_it() {
    let sandbox = sandbox();
    new_notes(&sandbox);
    let settings = add_as(
        &sandbox,
        "CLAUDE.md",
        ".claude/settings.json",
        "settings.json",
    );
    assert!(
        settings.contains("!! CAN RUN CODE: Claude Code settings"),
        "{settings}"
    );
    let mcp = add_as(&sandbox, "CLAUDE.md", ".mcp.json", "mcp.json");
    assert!(
        mcp.contains("!! CAN RUN CODE: MCP servers run commands"),
        "{mcp}"
    );
    let envrc = add_as(&sandbox, "CLAUDE.md", ".envrc", "envrc");
    assert!(
        envrc.contains("!! CAN RUN CODE: direnv runs .envrc"),
        "{envrc}"
    );
    let plain = add_as(&sandbox, "CLAUDE.md", "notes.md", "notes.md");
    assert!(!plain.contains("CAN RUN CODE"), "{plain}");
}

#[test]
fn an_executable_script_is_stored_executable_and_marked() {
    let sandbox = sandbox();
    let script = sandbox.project().join("check.sh");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    new_notes(&sandbox);
    let added = add_as(&sandbox, "check.sh", "hooks/check.sh", "check.sh");
    assert!(
        added.contains("(replace, EXECUTABLE) from notes/check.sh"),
        "{added}"
    );
    assert!(
        added.contains("!! CAN RUN CODE: executable file; script"),
        "{added}"
    );
    let stored = sandbox
        .library
        .path()
        .join("local/fragments/notes/check.sh");
    assert_ne!(
        std::fs::metadata(stored).unwrap().permissions().mode() & 0o111,
        0
    );
}

#[test]
fn porcelain_prints_the_documented_records() {
    let sandbox = sandbox();
    let new = [
        "--porcelain",
        "template",
        "new",
        "notes",
        "--description",
        "N",
    ];
    let created = succeeded(&sandbox, &new);
    let head = sandbox.library.head();
    assert!(
        created.ends_with(&format!("\nstored\tnotes\tcreated\t{head}\n")),
        "{created}"
    );
    let arguments = ["--porcelain", "template", "add", "notes", "check.sh"];
    let options = ["--target", ".envrc", "--merge-type", "replace", "--render"];
    let added = succeeded(&sandbox, &[&arguments[..], &options[..]].concat());
    let records: Vec<&str> = added.lines().skip(1).collect();
    let head = sandbox.library.head();
    let stored = format!("stored\tnotes\tchanged\t{head}");
    let expected = [
        "added\tnotes/check.sh\t.envrc\treplace\trendered\tplain",
        "mark\t.envrc\tenvrc",
        "mark\t.envrc\tscript",
        &stored,
    ];
    assert_eq!(records, expected);
}

/// `template add notes <file> --target <target> --merge-type replace --as <path>`.
fn add_as(sandbox: &ApplySandbox, file: &str, target: &str, path: &str) -> String {
    let arguments = ["template", "add", "notes", file, "--target", target];
    let options = ["--merge-type", "replace", "--as", path];
    succeeded(sandbox, &[&arguments[..], &options[..]].concat())
}
