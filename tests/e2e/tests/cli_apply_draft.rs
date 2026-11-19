//! `ctxm apply` with no template (TSK-170, REQ-009 §2.6): the project's draft reviewed, then
//! written exactly as `ctxm draft show --out` wrote it; afterwards `ctxm status` names the
//! project's own layer in words for people and `.` for scripts.

use std::fs;
use std::path::Path;

use ctxm_e2e::apply_sandbox::{identifier_of, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME_CODE: &str = r#"[[entry]]
fragment = "game.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "run.sh"
target = "scripts/run.sh"
merge-type = "replace"
"#;

const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

/// A new folder with a draft of `game-code` (with an executable script) and `nix`, and the
/// owner's own `CLAUDE.md` part.
fn drafted() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game.md", b"# Game\n\nGame rules.\n");
    sandbox.executable_fragment("run.sh", b"#!/bin/sh\necho run\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    sandbox.commit();
    sandbox.project_file("project.md", b"# Project\n\nOur project.\n");
    ok(&sandbox, &["draft", "add", "game-code"]);
    ok(&sandbox, &["draft", "add", "nix"]);
    let own = ["draft", "add-file", "project.md", "--target", "CLAUDE.md"];
    ok(&sandbox, &own);
    sandbox
}

/// The draft without `nix` applied: `game-code` and the project's own part of `CLAUDE.md`.
fn applied_game_code_and_own() -> ApplySandbox {
    let sandbox = drafted();
    ok(&sandbox, &["draft", "remove", "nix"]);
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(&sandbox, &["apply", "--yes", &identifier]);
    sandbox
}

/// Runs `ctxm` in the project; it must exit 0. Returns stdout.
fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

#[test]
fn the_dry_run_reviews_every_file_with_its_marks_and_writes_nothing() {
    let sandbox = drafted();
    let before = sandbox.snapshot();

    let reviewed = ok(&sandbox, &["apply", "--dry-run"]);

    assert!(
        reviewed.starts_with("apply the draft (commit "),
        "{reviewed}"
    );
    let setup = "templates game-code, nix, then the project's own, all at commit";
    assert!(reviewed.contains(setup), "{reviewed}");
    assert!(reviewed.contains("create     CLAUDE.md (markdown-merge)"));
    assert!(reviewed.contains("create     scripts/run.sh (replace, EXECUTABLE)"));
    assert!(reviewed.contains("!! CAN RUN CODE: "), "{reviewed}");
    assert!(reviewed.contains("1 change can run code (marked !!)."));
    assert!(reviewed.contains("Dry run: nothing was written."));
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn applying_with_the_identifier_writes_what_draft_show_wrote_and_ends_the_draft() {
    let sandbox = drafted();
    let shown = sandbox.home().join("shown");
    ok(&sandbox, &["draft", "show", "--out", path(&shown)]);
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));

    let written = ok(&sandbox, &["apply", "--yes", &identifier]);

    assert!(
        written.contains("Applied the draft at commit "),
        "{written}"
    );
    assert!(written.contains("then the project's own; 2 managed files."));
    for (file, bytes) in snapshot_of(&shown) {
        let target = file.strip_prefix(&shown).expect("in the folder");
        let applied = fs::read(sandbox.project().join(target)).expect("written");
        assert_eq!(applied, bytes, "{}", target.display());
    }
    assert!(!sandbox.project().join(".ctxm/draft").exists());
    let lock = sandbox.read(".ctxm/ctxm.lock");
    for name in ["\"game-code\"", "\"nix\"", "\".\""] {
        assert!(lock.contains(name), "{name}\n{lock}");
    }
}

#[test]
fn scripts_review_the_draft_with_the_identifier_draft_show_printed() {
    let sandbox = drafted();
    let shown = ok(&sandbox, &["--porcelain", "draft", "show"]);
    let draft = shown.lines().find(|line| line.starts_with("draft\t"));

    let reviewed = ok(&sandbox, &["--porcelain", "apply", "--dry-run"]);

    let records: Vec<&str> = reviewed.lines().skip(1).collect();
    assert_eq!(Some(records[0]), draft, "{reviewed}");
    let setup = ["draft-template\tgame-code", "draft-template\tnix"];
    assert_eq!(records[1..3], setup);
    assert!(records[3].starts_with("draft-own\tCLAUDE.md\t"));
    assert!(records.contains(&"change\tscripts/run.sh\tcreate\treplace\texecutable"));
    assert!(records.contains(&"mark\tscripts/run.sh\texecutable"));
}

#[test]
fn a_yes_answer_writes_the_draft_and_scripts_get_each_template_applied() {
    let sandbox = drafted();

    let output = sandbox.answering("y\n", &["--porcelain", "apply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let applied: Vec<String> = stdout_of(&output)
        .lines()
        .filter(|line| line.starts_with("applied\t"))
        .map(|line| line.split('\t').nth(1).expect("a name").to_string())
        .collect();
    assert_eq!(applied, ["game-code", "nix"]);
    assert!(sandbox.read("CLAUDE.md").contains("Our project."));
}

#[test]
fn status_names_the_projects_own_layer_in_words_and_porcelain_marks_it_with_a_dot() {
    let sandbox = applied_game_code_and_own();

    let status = ok(&sandbox, &["status"]);
    let records = ok(&sandbox, &["--porcelain", "status"]);

    let own = "unchanged  CLAUDE.md (game-code, the project's own)";
    assert!(status.contains(own), "{status}");
    assert!(status.contains("unchanged  scripts/run.sh (game-code)"));
    assert!(
        !status.contains(" .)") && !status.contains(", ."),
        "{status}"
    );
    let file = "file\tCLAUDE.md\tunchanged\tgame-code\t.";
    assert!(records.lines().any(|line| line == file), "{records}");
}

#[test]
fn a_template_added_later_is_reviewed_with_the_projects_own_layer_on_top() {
    let sandbox = applied_game_code_and_own();

    let reviewed = ok(&sandbox, &["apply", "nix", "--dry-run"]);

    let setup = "templates game-code, nix, then the project's own, all at commit";
    assert!(reviewed.contains(setup), "{reviewed}");
}

fn path(folder: &Path) -> &str {
    folder.to_str().expect("a UTF-8 path")
}
