//! The `unreadable` record of `ctxm library status` escapes its reason once
//! (`.claude/rules/cli.md` 5), through the built binary; the human line keeps it escaped.

use ctxm_core::library::escaped;
use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// A link holding a quote and an ESC, refused for the ESC.
const HOSTILE_LINK: &str = "a\"b\u{1b}[31m";

/// The reason as the core gives it, before any escape.
fn plain_reason() -> String {
    format!(
        "template `refused`, entry 1 (link `{HOSTILE_LINK}`): link `{HOSTILE_LINK}` is refused: \
         the path contains a control or invisible character"
    )
}

fn library_with_a_hostile_link() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let manifest = "[[entry]]\nlink = \"a\\\"b\\u001b[31m\"\n";
    sandbox.template("refused", manifest);
    sandbox.commit();
    sandbox
}

fn stdout_of_status(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

// catches: an `unreadable` reason escaped twice in porcelain (`\\\"`, `\\u{1b}`), so a script
// that unescapes the field once still reads escapes instead of the reason.
#[test]
fn the_unreadable_field_unescapes_once_to_the_plain_reason() {
    let sandbox = library_with_a_hostile_link();
    let records = stdout_of_status(&sandbox, &["--porcelain", "library", "status"]);
    let record = records.lines().nth(1).unwrap_or_default();
    let fields: Vec<&str> = record.split('\t').collect();
    let expected_reason = escaped(&plain_reason());
    assert_eq!(
        fields,
        ["library-warning", "unreadable", "refused", &expected_reason]
    );
}

// catches: the human line of an `unreadable` template printing the link's quote or ESC raw.
#[test]
fn the_human_line_keeps_the_reason_escaped() {
    let sandbox = library_with_a_hostile_link();
    let text = stdout_of_status(&sandbox, &["library", "status"]);
    assert!(!text.contains('\u{1b}'), "{text:?}");
    assert!(text.contains(&escaped(HOSTILE_LINK)), "{text:?}");
}
