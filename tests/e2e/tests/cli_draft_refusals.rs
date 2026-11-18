//! What `ctxm draft` refuses (TSK-161): an unknown template, an own file inside `.ctxm/`, a
//! preview of a draft without templates, and `--out` into the project or a folder in use. Each
//! exits 1 and leaves the project as it was.

use std::fs;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};

const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

/// A library with `nix` and a project with the owner's `notes.md`.
fn sandbox() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("nix", NIX);
    sandbox.fragment("nix.md", b"# Nix\n");
    sandbox.commit();
    sandbox.project_file("notes.md", b"Mine.\n");
    sandbox
}

/// Runs `ctxm` in the project: it must exit 1, change nothing, and say `reason`.
fn refused(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let before = sandbox.snapshot();

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    assert!(
        stderr_of(&output).contains(reason),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
}

#[test]
fn an_unknown_template_is_refused_and_no_draft_is_started() {
    let sandbox = sandbox();

    refused(&sandbox, &["draft", "add", "missing"], "missing");

    assert!(!sandbox.project().join(".ctxm").exists());
}

#[test]
fn an_own_file_inside_the_history_folder_is_refused() {
    let sandbox = sandbox();
    let arguments = [
        "draft",
        "add-file",
        "notes.md",
        "--target",
        ".ctxm/ctxm.lock",
    ];

    refused(&sandbox, &arguments, "inside .ctxm/");
}

#[test]
fn a_draft_without_templates_cannot_be_previewed() {
    let sandbox = sandbox();
    let added = sandbox.run(&["draft", "add-file", "notes.md", "--target", "NOTES.md"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));

    refused(&sandbox, &["draft", "show"], "at least one template");
}

#[test]
fn the_result_is_never_written_inside_the_project_or_into_a_folder_in_use() {
    let sandbox = sandbox();
    let added = sandbox.run(&["draft", "add", "nix"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    let used = sandbox.home().join("used");
    fs::create_dir_all(&used).expect("folder");
    fs::write(used.join("keep.txt"), b"keep").expect("file");

    refused(
        &sandbox,
        &["draft", "show", "--out", "result"],
        "inside the project",
    );
    refused(
        &sandbox,
        &["draft", "show", "--out", "."],
        "inside the project",
    );
    let used = used.to_str().expect("a UTF-8 path");
    refused(&sandbox, &["draft", "show", "--out", used], "not empty");
}

#[test]
fn removing_what_the_draft_does_not_hold_is_refused() {
    let sandbox = sandbox();

    refused(&sandbox, &["draft", "remove", "nix"], "not in the draft");
    refused(
        &sandbox,
        &["draft", "remove-file", "notes.md"],
        "not one of the draft's own",
    );
    refused(&sandbox, &["draft", "drop"], "there is no draft");
}
