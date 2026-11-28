//! A command line clap cannot understand is refused as every other input is: one `error:` line,
//! the hostile text escaped and cut, exit code 1, nothing written in the home, the project or the
//! library (`.claude/rules/cli.md` 5-6, network-security 3, 13).

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::expected_runs::{refused_despite_yes, snapshots};

fn hostile_texts() -> Vec<String> {
    vec![
        "\u{1b}[31mred\u{1b}]0;title\u{7}".to_string(),
        "\u{202e}gnp.exe".to_string(),
        "first\nerror: forged\nsecond".to_string(),
        "x".repeat(100_000),
    ]
}

// catches: clap printing a stray argument or a bad value raw, so an escape, a bidi mark, a line
// break or 100 KB reach the terminal, or a refused line writing anything.
#[test]
fn a_hostile_stray_argument_or_value_is_refused_escaped_and_cut_and_writes_nothing() {
    let sandbox = ApplySandbox::empty();
    let before = (
        snapshots(&sandbox, sandbox.home()),
        snapshots(&sandbox, sandbox.project()),
    );
    for hostile in hostile_texts() {
        let value = format!("--dry-run={hostile}");
        for arguments in [
            &["status", &hostile][..],
            &["apply", &value],
            &["--nope", &hostile],
        ] {
            let output = sandbox.answering("y\n", arguments);

            assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output).len());
            let stderr = stderr_of(&output);
            assert_eq!(stderr.lines().count(), 1, "{stderr}");
            assert!(stderr.starts_with("error: "), "{stderr}");
            assert!(
                !stderr.contains(['\u{1b}', '\u{202e}', '\u{7}']),
                "{stderr}"
            );
            assert!(stderr.len() < 600, "{}", stderr.len());
            assert_eq!(stdout_of(&output), "");
        }
    }
    let after = (
        snapshots(&sandbox, sandbox.home()),
        snapshots(&sandbox, sandbox.project()),
    );
    assert_eq!(after, before);
}

// catches: a refusal cut at clap's first line, so the argument a command is missing goes unnamed,
// or a hint that names the top help instead of the command's own.
#[test]
fn a_missing_argument_is_named_with_the_commands_own_help() {
    let sandbox = ApplySandbox::empty();
    for (arguments, argument, help) in [
        (&["show"][..], "<TEMPLATE[@VERSION]>", "ctxm show"),
        (&["resolve"], "<FILE>", "ctxm resolve"),
        (
            &["template", "release", "coding"],
            "<VERSION>",
            "ctxm template release",
        ),
        (
            &["apply", "--commit", "abcd"],
            "<TEMPLATE[@VERSION]>",
            "ctxm apply",
        ),
        (
            &["update", "--commit", "abcd"],
            "<TEMPLATE[@VERSION]>",
            "ctxm update",
        ),
    ] {
        let named = format!(
            "error: the following required arguments were not provided: {argument}; \
             see `{help} --help`\n"
        );
        refused_despite_yes(&sandbox, arguments, &named);
    }
}

// catches: a line naming no subcommand refused with the command's description as its reason,
// instead of the command's help on stderr with exit code 1.
#[test]
fn a_missing_subcommand_prints_the_commands_help_and_fails() {
    let sandbox = Sandbox::with_empty_home();
    for (arguments, usage) in [
        (&[][..], "Usage: ctxm [OPTIONS] <COMMAND>"),
        (&["draft"], "Usage: ctxm draft [OPTIONS] <COMMAND>"),
    ] {
        let before = snapshot_of(sandbox.home());

        let output = sandbox.run(arguments);

        assert_eq!(exit_code(&output), 1, "{arguments:?}");
        assert_eq!(stdout_of(&output), "", "{arguments:?}");
        let stderr = stderr_of(&output);
        assert!(stderr.contains(usage), "{arguments:?}: {stderr}");
        assert!(!stderr.contains("error:"), "{arguments:?}: {stderr}");
        assert_eq!(snapshot_of(sandbox.home()), before, "{arguments:?} wrote");
    }
}
