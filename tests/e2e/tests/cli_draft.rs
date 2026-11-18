//! `ctxm draft` (TSK-161, REQ-009 §2.3–2.5, §2a.1–2a.3, §2a.7): a draft made in a new folder,
//! its result listed and shown with marks, written to a folder, then taken apart and dropped;
//! nothing outside `.ctxm/` changes on the way.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME_CODE: &str = r#"[[entry]]
fragment = "game.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "game-rule.md"
target = ".claude/rules/game.md"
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

/// A library with `game-code` and `nix`, and a folder holding only the owner's `project.md`.
fn new_folder() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game.md", b"# Game\n\nGame rules.\n");
    sandbox.fragment("game-rule.md", b"Keep frames short.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    sandbox.fragment("flake.nix", b"{ }\n");
    sandbox.commit();
    sandbox.project_file("project.md", b"# Project\n\nOur project.\n");
    sandbox
}

/// The new folder with the draft of the first scenario.
fn drafted() -> ApplySandbox {
    let sandbox = new_folder();
    ok(&sandbox, &["draft", "add", "game-code"]);
    ok(&sandbox, &["draft", "add", "nix"]);
    ok(
        &sandbox,
        &["draft", "add-file", "project.md", "--target", "CLAUDE.md"],
    );
    sandbox
}

/// Runs `ctxm` in the project; it must exit 0. Returns stdout.
fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// The project's files outside `.ctxm/`.
fn outside_history(sandbox: &ApplySandbox) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = sandbox.snapshot();
    files.retain(|path, _| !path.starts_with(sandbox.project().join(".ctxm")));
    files
}

#[test]
fn a_draft_for_a_new_folder_lists_every_resulting_file_and_writes_only_ctxm() {
    let sandbox = new_folder();
    let before = outside_history(&sandbox);

    ok(&sandbox, &["draft", "add", "game-code"]);
    ok(&sandbox, &["draft", "add", "nix"]);
    let added = ["draft", "add-file", "project.md", "--target", "CLAUDE.md"];
    let stored = ok(&sandbox, &added);
    let listed = ok(&sandbox, &["draft", "show"]);

    assert!(stored.contains("templates: game-code, nix"), "{stored}");
    assert!(stored.contains("the project's own: CLAUDE.md"), "{stored}");
    for file in ["CLAUDE.md", ".claude/rules/game.md", "flake.nix"] {
        assert!(listed.contains(&format!(" {file}")), "{listed}");
    }
    assert!(
        listed.contains("CLAUDE.md  (game-code, nix, the project's own)"),
        "{listed}"
    );
    assert_eq!(outside_history(&sandbox), before);
    assert!(sandbox.project().join(".ctxm/draft/draft.toml").exists());
}

#[test]
fn a_file_is_shown_with_every_line_marked_for_people_and_for_agents() {
    let sandbox = drafted();

    let plain = ok(&sandbox, &["draft", "show", "CLAUDE.md"]);
    let porcelain = ok(&sandbox, &["--porcelain", "draft", "show", "CLAUDE.md"]);

    assert!(plain.starts_with("CLAUDE.md: create\n"), "{plain}");
    let marked = [
        "game-code         | Game rules.",
        "nix               | Use nix.",
    ];
    for line in marked
        .into_iter()
        .chain(["the project's own | Our project."])
    {
        assert!(plain.contains(line), "{line}\n{plain}");
    }
    assert!(!plain.contains("| .") && !plain.contains(" . "), "{plain}");
    let records: Vec<&str> = porcelain.lines().skip(1).collect();
    assert!(porcelain.starts_with("library\t"), "{porcelain}");
    assert_eq!(
        records[0],
        "draft-file\tCLAUDE.md\tcreate\tclean\tgame-code\tnix\t."
    );
    assert!(records.contains(&"draft-line\tCLAUDE.md\t1\tgame-code\t# Game"));
    assert!(records
        .iter()
        .any(|line| line.ends_with("\t.\tOur project.")));
    assert!(records.iter().any(|line| line.ends_with("\tnix\tUse nix.")));
}

#[test]
fn the_result_is_written_to_a_new_folder_and_the_project_is_unchanged() {
    let sandbox = drafted();
    let before = sandbox.snapshot();
    let folder = sandbox.home().join("result");
    let shown = ok(&sandbox, &["draft", "show", "CLAUDE.md"]);

    let written = ok(&sandbox, &["draft", "show", "--out", path(&folder)]);

    assert!(written.contains("Wrote 3 files"), "{written}");
    let result = snapshot_of(&folder);
    assert_eq!(result.len(), 3);
    assert_eq!(
        fs::read(folder.join("flake.nix")).expect("written"),
        b"{ }\n"
    );
    let claude = fs::read_to_string(folder.join("CLAUDE.md")).expect("written");
    for text in ["# Game", "Use nix.", "Our project."] {
        assert!(claude.contains(text) && shown.contains(text), "{claude}");
    }
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn removing_changes_the_draft_as_named_and_drop_leaves_no_draft() {
    let sandbox = drafted();

    let removed = ok(&sandbox, &["draft", "remove", "nix"]);
    assert!(removed.contains("templates: game-code\n"), "{removed}");
    let removed_file = ok(
        &sandbox,
        &["--porcelain", "draft", "remove-file", "CLAUDE.md"],
    );
    assert!(
        removed_file.ends_with("\ndraft-template\tgame-code\n"),
        "{removed_file}"
    );
    let listed = ok(&sandbox, &["draft", "show"]);
    assert!(!listed.contains("flake.nix"), "{listed}");
    assert!(listed.contains("CLAUDE.md  (game-code)"), "{listed}");
    ok(&sandbox, &["draft", "drop"]);

    assert!(!sandbox.project().join(".ctxm/draft").exists());
    assert!(!sandbox.project().join(".ctxm").exists());
    let shown = sandbox.run(&["draft", "show"]);
    assert_eq!(exit_code(&shown), 1);
    assert!(stderr_of(&shown).contains("there is no draft"));
}

fn path(folder: &std::path::Path) -> &str {
    folder.to_str().expect("a UTF-8 path")
}
