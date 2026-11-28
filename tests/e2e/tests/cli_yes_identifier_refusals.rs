//! A `--yes` text that names no plan (`.claude/rules/network-security.md` 1, 3 and 14): `apply`,
//! the draft's apply, `update`, `unapply` and `template release` refuse it with one `error:` line
//! that shows it escaped and cut, never whole or raw, and write nothing in the home (the project,
//! the registry, ctxm's data) or the library.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use ctxm_e2e::apply_sandbox::{answered, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::draft_sandbox::drafted_rules;
use ctxm_e2e::expected_runs::{agreed, snapshots};
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};

/// 100 KB: the most one argument may hold on Linux is 128 KiB.
const HUGE: usize = 100_000;

/// ESC opening a colour, a line break and a right-to-left override, inside the first 64
/// characters: printed raw, each would forge or hide what the terminal shows.
const HOSTILE_START: &str = "ab\u{1b}[31m\n\u{202e}";

/// `HOSTILE_START` as the refusal prints it: 22 characters.
const HOSTILE_START_ESCAPED: &str = "ab\\u{1b}[31m\\n\\u{202e}";

/// The echo of `--yes <HOSTILE_START><x...>`: escaped, cut after 64 printed characters, then
/// `...`.
fn hostile_echo() -> String {
    let rest = 64 - HOSTILE_START_ESCAPED.chars().count();
    format!("`--yes {HOSTILE_START_ESCAPED}{}...`", "x".repeat(rest))
}

fn hostile_yes() -> String {
    format!("{HOSTILE_START}{}", "x".repeat(HUGE))
}

/// `coding` released at 2.0 and changed since, so every command plans.
fn library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let at_2_0 = TemplateRelease {
        template: "coding",
        version: "2.0",
        released_at: 100,
    };
    release_template(&sandbox.library, &at_2_0);
    commit_template(&sandbox.library, "coding", "work after 2.0");
    sandbox
}

/// The library with `coding@2.0` applied to the project.
fn applied() -> ApplySandbox {
    let sandbox = library();
    agreed(&sandbox, &["apply", "coding@2.0"]);
    sandbox
}

/// The run answers `y`, so a missed refusal would write.
fn assert_cut_refusal(sandbox: &ApplySandbox, arguments: &[&str]) {
    let before = snapshots(sandbox, sandbox.home());
    let output = sandbox.answering("y\n", &[arguments, &["--yes", &hostile_yes()]].concat());
    let stderr = stderr_of(&output);
    let shown: String = stderr.chars().take(600).collect();

    assert_eq!(exit_code(&output), 1, "{arguments:?}: {shown}");
    assert!(stderr.contains(&hostile_echo()), "{arguments:?}: {shown}");
    assert!(
        !stderr.contains(['\u{1b}', '\u{202e}']),
        "{arguments:?}: {shown}"
    );
    assert_eq!(
        stderr.matches("error:").count(),
        1,
        "{arguments:?}: {shown}"
    );
    assert!(stderr.len() < 600, "{arguments:?}: {} bytes", stderr.len());
    assert_eq!(
        snapshots(sandbox, sandbox.home()),
        before,
        "{arguments:?} wrote"
    );
}

// catches: a huge `--yes` echoed whole in the refusal (v0.8-T-3 observation 2).
#[test]
fn a_hostile_yes_is_cut_and_escaped_in_the_refusal_of_apply() {
    assert_cut_refusal(&library(), &["apply", "coding"]);
}

// catches: the draft's apply echoing a huge `--yes` whole, past the shared cut (4L r1 finding 1).
#[test]
fn a_hostile_yes_is_cut_and_escaped_in_the_refusal_of_the_drafts_apply() {
    assert_cut_refusal(&drafted_rules(), &["apply"]);
}

// catches: a `--yes` echo that is cut but not escaped, or a refusal that writes (4L r1 findings
// 3 and 4).
#[test]
fn a_hostile_yes_is_cut_and_escaped_in_the_refusals_of_update_and_unapply() {
    let sandbox = applied();
    assert_cut_refusal(&sandbox, &["update", "coding"]);
    assert_cut_refusal(&sandbox, &["unapply"]);
}

// catches: a huge `--yes` echoed whole in the refusal (v0.8-T-3 observation 2), or a refused
// release that still commits or tags in the library (4L r1 finding 3).
#[test]
fn a_hostile_yes_is_cut_and_escaped_in_the_refusal_of_a_release() {
    assert_cut_refusal(&library(), &["template", "release", "coding", "3.0"]);
}

// catches: a `--yes` that is not UTF-8 read lossily and compared, or echoed raw, by any command
// that takes it: the draft's apply, update and unapply included.
#[test]
fn a_yes_that_is_not_utf8_is_refused_before_anything_is_planned() {
    let sandbox = library();
    let before = snapshots(&sandbox, sandbox.home());
    let yes = OsStr::from_bytes(b"ab\xff");
    let commands: [&[&str]; 5] = [
        &["apply", "coding"],
        &["apply"],
        &["update"],
        &["unapply"],
        &["template", "release", "coding", "3.0"],
    ];
    for command in commands {
        let mut arguments: Vec<&OsStr> = command.iter().map(|word| word.as_ref()).collect();
        arguments.extend(["--yes".as_ref(), yes]);
        let output = answered(sandbox.command_with_os_arguments(&arguments), "y\n");

        assert_eq!(exit_code(&output), 1, "{command:?}: {}", stderr_of(&output));
        assert!(stderr_of(&output).contains("error: invalid UTF-8"));
        assert!(
            !output.stderr.contains(&0xff),
            "{command:?}: a raw byte reached stderr"
        );
        assert_eq!(
            snapshots(&sandbox, sandbox.home()),
            before,
            "{command:?} wrote"
        );
    }
}

// catches: a `--yes` cut by its raw characters, so 64 bidi marks echo as 512 printed characters
// where the docs promise 64.
#[test]
fn a_yes_of_bidi_marks_is_echoed_within_64_printed_characters() {
    let sandbox = library();
    let before = snapshots(&sandbox, sandbox.home());
    let yes = "\u{202e}".repeat(100);
    let output = sandbox.answering("y\n", &["apply", "coding", "--yes", &yes]);
    let stderr = stderr_of(&output);

    assert_eq!(exit_code(&output), 1, "{stderr}");
    let echo = format!("`--yes {}...`", "\\u{202e}".repeat(8));
    assert!(stderr.contains(&echo), "{stderr}");
    assert!(!stderr.contains('\u{202e}'), "{stderr}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before, "apply wrote");
}
