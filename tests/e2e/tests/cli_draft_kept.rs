//! What `ctxm draft show` and the draft's apply review say beyond the marks (TSK-172): a file a
//! dropped template leaves behind is kept as it is and no longer managed, for people and for
//! scripts; a line's text is escaped as `ctxm diff` escapes file content.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME_CODE: &str = r#"[[entry]]
fragment = "game.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "flake.nix"
target = "flake.nix"
merge-type = "replace"
"#;

/// The words a file left behind is told with.
const LEFT_BEHIND: &str = "kept as it is; no longer managed";

/// A project with `game-code` applied, from a library that also has `nix`.
fn with_game_code() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game.md", b"# Game\n\nGame rules.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    sandbox.fragment("flake.nix", b"{ }\n");
    sandbox.commit();
    applied(&sandbox, &["apply", "game-code"]);
    sandbox
}

/// `[game-code, nix]` applied, the owner's edit in `flake.nix` (only nix writes it), and a draft
/// that removes nix.
fn nix_dropped_after_an_edit() -> ApplySandbox {
    let sandbox = with_game_code();
    applied(&sandbox, &["apply", "nix"]);
    sandbox.project_file("flake.nix", b"{ edited = true; }\n");
    ok(&sandbox, &["draft", "remove", "nix"]);
    sandbox
}

/// Reviews the command with `--dry-run`, then writes it with the identifier shown.
fn applied(sandbox: &ApplySandbox, command: &[&str]) {
    let reviewed = sandbox.run(&[command, &["--dry-run"]].concat());
    let identifier = identifier_of(&reviewed);
    ok(sandbox, &[command, &["--yes", &identifier]].concat());
}

/// Runs `ctxm` in the project; it must exit 0. Returns stdout.
fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

#[test]
fn draft_show_says_a_dropped_templates_edited_file_is_no_longer_managed() {
    let sandbox = nix_dropped_after_an_edit();

    let listed = ok(&sandbox, &["draft", "show"]);
    let shown = ok(&sandbox, &["draft", "show", "flake.nix"]);
    let records = ok(&sandbox, &["--porcelain", "draft", "show"]);
    let file_records = ok(&sandbox, &["--porcelain", "draft", "show", "flake.nix"]);

    let line = format!("  keep      flake.nix  (already in the file); {LEFT_BEHIND}");
    assert!(listed.contains(&line), "{listed}");
    assert!(!listed.contains(&format!("CLAUDE.md  (game-code); {LEFT_BEHIND}")));
    let heading = format!("flake.nix: keep, {LEFT_BEHIND}\n");
    assert!(shown.starts_with(&heading), "{shown}");
    let kept = "draft-file\tflake.nix\tkeep\tclean\nno-longer-managed\tflake.nix";
    assert!(records.contains(kept), "{records}");
    assert_eq!(records.matches("no-longer-managed").count(), 1);
    assert!(file_records.contains(kept), "{file_records}");
}

#[test]
fn the_drafts_apply_review_says_the_same_and_keeps_the_file() {
    let sandbox = nix_dropped_after_an_edit();

    let reviewed = ok(&sandbox, &["apply", "--dry-run"]);
    let records = ok(&sandbox, &["--porcelain", "apply", "--dry-run"]);
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(&sandbox, &["apply", "--yes", &identifier]);

    let note = format!("keep       flake.nix (replace)\n           {LEFT_BEHIND}\n");
    assert!(reviewed.contains(&note), "{reviewed}");
    assert!(records.contains("change\tflake.nix\tkeep\t"), "{records}");
    assert!(
        records.ends_with("\nno-longer-managed\tflake.nix\n"),
        "{records}"
    );
    assert_eq!(sandbox.read("flake.nix"), "{ edited = true; }\n");
    let status = ok(&sandbox, &["status"]);
    assert!(!status.contains("flake.nix"), "{status}");
}

#[test]
fn a_shown_line_is_escaped_as_diff_escapes_the_same_content() {
    let sandbox = with_game_code();
    let text = "say \"hi\" in C:\\games\tnow";
    let claude = format!("{}{text}\n", sandbox.read("CLAUDE.md"));
    sandbox.project_file("own.md", format!("{text}\n").as_bytes());
    ok(
        &sandbox,
        &["draft", "add-file", "own.md", "--target", "CLAUDE.md"],
    );
    let shown = ok(&sandbox, &["draft", "show", "CLAUDE.md"]);
    sandbox.project_file("CLAUDE.md", claude.as_bytes());

    let diff = ok(&sandbox, &["diff"]);

    let added = diff.lines().find_map(|line| line.strip_prefix("+say"));
    let escaped = format!("say{}", added.expect("the added line"));
    assert_eq!(escaped, "say \"hi\" in C:\\games\\u{9}now");
    assert!(
        shown.contains(&format!("the project's own | {escaped}\n")),
        "{shown}"
    );
}
