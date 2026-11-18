//! `ctxm apply` on a project that has a template (TSK-154, REQ-009 §2.1): the new template joins
//! at the end of the project's list, and the owner's edits and the other template's parts stay.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const A: &str = r#"[[entry]]
fragment = "a.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

const B: &str = r#"[[entry]]
fragment = "b.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "b-rule.md"
target = ".claude/rules/b.md"

[[entry]]
fragment = "b-hook.sh"
target = "hooks/b.sh"
"#;

/// A library with `a` and `b`, and a project with `a` applied and CLAUDE.md edited by the owner.
fn with_a_and_an_edit() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("a", A);
    sandbox.template("b", B);
    sandbox.fragment("a.md", b"# A\n\nFrom a.\n");
    sandbox.fragment("b.md", b"# B\n\nFrom b.\n");
    sandbox.fragment("b-rule.md", b"Rule of b.\n");
    sandbox.fragment("b-hook.sh", b"#!/bin/sh\necho b\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Mine\n\nMy notes.\n");
    let first = sandbox.answering("y\n", &["apply", "a"]);
    assert_eq!(exit_code(&first), 0, "{}", stderr_of(&first));
    let edited = sandbox
        .read("CLAUDE.md")
        .replace("My notes.", "My notes, edited.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    sandbox
}

#[test]
fn a_second_template_joins_and_keeps_the_owners_edits() {
    let sandbox = with_a_and_an_edit();

    let added = sandbox.answering("y\n", &["apply", "b"]);

    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    let review = stdout_of(&added);
    assert!(review.contains("templates a, b"), "{review}");
    assert!(review.contains("!! CAN RUN CODE"), "{review}");
    let claude = sandbox.read("CLAUDE.md");
    let expected = "# Mine\n\nMy notes, edited.\n\n# A\n\nFrom a.\n\n# B\n\nFrom b.\n";
    assert_eq!(claude, expected);
    assert_eq!(sandbox.read(".claude/rules/b.md"), "Rule of b.\n");
    let lock = sandbox.read(".ctxm/ctxm.lock");
    let a_at = lock.find("name = \"a\"").expect("a in the lock");
    let b_at = lock.find("name = \"b\"").expect("b in the lock");
    assert!(a_at < b_at, "{lock}");
    assert!(lock.contains("templates = [\"a\", \"b\"]"), "{lock}");
}
