//! What `ctxm apply` with no template refuses (TSK-170, REQ-009 §2a.2): an identifier whose plan
//! changed since it was shown, because the library or a project file moved, and a project with
//! no draft. Each exits 1 and leaves the project as it was.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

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

/// The sandbox with a draft of `nix`, and the identifier `draft show` printed for it.
fn shown_draft() -> (ApplySandbox, String) {
    let sandbox = sandbox();
    assert_eq!(exit_code(&sandbox.run(&["draft", "add", "nix"])), 0);
    let shown = stdout_of(&sandbox.run(&["--porcelain", "draft", "show"]));
    let draft = shown.lines().find(|line| line.starts_with("draft\t"));
    let identifier = draft.and_then(|line| line.split('\t').nth(3));
    let identifier = identifier.unwrap_or_else(|| panic!("a draft record in:\n{shown}"));
    (sandbox, identifier.to_string())
}

/// Runs `ctxm` in the project: it must exit 1, change nothing, and return stderr.
fn refused(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let before = sandbox.snapshot();

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
    stderr_of(&output)
}

#[test]
fn an_identifier_is_refused_once_the_library_moved_and_the_message_says_so() {
    let (sandbox, identifier) = shown_draft();
    sandbox.fragment("nix.md", b"# Nix\n\nUse flakes.\n");
    let moved = sandbox.commit();

    let message = refused(&sandbox, &["apply", "--yes", &identifier]);

    assert!(message.contains("the plan changed since"), "{message}");
    let library =
        format!("the library moved since the draft was made: it is planned at commit {moved}");
    assert!(message.contains(&library), "{message}");
}

#[test]
fn an_identifier_is_refused_once_a_project_file_changed() {
    let (sandbox, identifier) = shown_draft();
    sandbox.project_file("CLAUDE.md", b"# Mine\n");

    let message = refused(&sandbox, &["apply", "--yes", &identifier]);

    assert!(message.contains("the plan changed since"), "{message}");
    assert!(!message.contains("library moved"), "{message}");
    assert!(sandbox.project().join(".ctxm/draft/draft.toml").exists());
}

#[test]
fn without_a_template_or_a_draft_apply_says_to_name_one_or_make_one() {
    let sandbox = sandbox();

    let message = refused(&sandbox, &["apply"]);

    assert!(message.contains("name a template"), "{message}");
    assert!(message.contains("make a draft"), "{message}");
}

#[test]
fn values_without_a_draft_are_refused_as_no_draft() {
    // catches: `--var` with no template being read as something other than a missing draft.
    let sandbox = sandbox();

    let message = refused(&sandbox, &["apply", "--var", "name=value"]);

    assert!(message.contains("make a draft"), "{message}");
}
