//! A `--yes` text that names no plan (`.claude/rules/network-security.md` 1, 3 and 14): `apply`
//! and `template release` refuse it with one `error:` line that shows it escaped and cut, never
//! whole, and write nothing.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use ctxm_e2e::apply_sandbox::{answered, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};

/// 100 KB: the most one argument may hold on Linux is 128 KiB.
const HUGE: usize = 100_000;

/// `coding` released at 2.0 and changed since, so both commands plan.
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

fn assert_cut_refusal(sandbox: &ApplySandbox, arguments: &[&str], yes: &str) {
    let before = snapshot_of(sandbox.home());
    let output = sandbox.answering("y\n", &[arguments, &["--yes", yes]].concat());
    let stderr = stderr_of(&output);
    assert_eq!(
        exit_code(&output),
        1,
        "{}",
        &stderr[..stderr.len().min(300)]
    );
    assert!(stderr.contains(&format!("`--yes {}...`", &yes[..64])));
    assert!(stderr.len() < 600, "{} bytes", stderr.len());
    assert_eq!(snapshot_of(sandbox.home()), before);
}

// catches: a huge `--yes` echoed whole in the refusal (v0.8-T-3 observation 2).
#[test]
fn a_huge_yes_is_cut_in_the_refusal_of_apply() {
    assert_cut_refusal(&library(), &["apply", "coding"], &"a".repeat(HUGE));
}

// catches: a huge `--yes` echoed whole in the refusal (v0.8-T-3 observation 2).
#[test]
fn a_huge_yes_is_cut_in_the_refusal_of_a_release() {
    let arguments = ["template", "release", "coding", "3.0"];
    assert_cut_refusal(&library(), &arguments, &"b".repeat(HUGE));
}

// catches: a `--yes` that is not UTF-8 read lossily and compared, or echoed raw.
#[test]
fn a_yes_that_is_not_utf8_is_refused_before_anything_is_planned() {
    let sandbox = library();
    let before = snapshot_of(sandbox.home());
    let yes = OsStr::from_bytes(b"ab\xff");
    let commands: [&[&str]; 2] = [
        &["apply", "coding"],
        &["template", "release", "coding", "3.0"],
    ];
    for command in commands {
        let mut arguments: Vec<&OsStr> = command.iter().map(|word| word.as_ref()).collect();
        arguments.extend(["--yes".as_ref(), yes]);
        let output = answered(sandbox.command_with_os_arguments(&arguments), "y\n");

        assert_eq!(exit_code(&output), 1, "{command:?}: {}", stderr_of(&output));
        assert!(stderr_of(&output).contains("error: invalid UTF-8"));
        assert_eq!(snapshot_of(sandbox.home()), before);
    }
}
