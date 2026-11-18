//! `ctxm update` and `ctxm unapply` on a project with two templates (TSK-156, TSK-168, REQ-009
//! §2.1, §2.2, §2a.4, §2a.8): every template moves together, one comes out while the other
//! stays, every one comes out in one plan, and a file or a template the project does not have
//! behave as in 0.6.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME_CODE: &str = r#"[[entry]]
fragment = "game-code.md"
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
fragment = "nix-readme.md"
target = "README.md"

[[entry]]
fragment = "nix-rule.md"
target = ".claude/rules/nix.md"
"#;

const MINE: &str = "# Mine\n\nMy notes.\n";
const MY_README: &str = "My readme.\n";
const GAME_PART: &str = "# Game code\n\nFrom game-code.\n";

/// A library with game-code and nix, both writing CLAUDE.md; a project with its own CLAUDE.md
/// and README.md, game-code applied, then nix added.
fn with_game_code_and_nix() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game-code.md", GAME_PART.as_bytes());
    sandbox.fragment("game-rule.md", b"Rule of game-code.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nFrom nix.\n");
    sandbox.fragment("nix-readme.md", b"Readme of nix.\n");
    sandbox.fragment("nix-rule.md", b"Rule of nix.\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", MINE.as_bytes());
    sandbox.project_file("README.md", MY_README.as_bytes());
    for template in ["game-code", "nix"] {
        let applied = sandbox.answering("y\n", &["apply", template]);
        assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    }
    sandbox
}

/// Commits newer versions of both templates' parts of CLAUDE.md; returns the commit.
fn newer_versions(sandbox: &ApplySandbox) -> String {
    sandbox.fragment("game-code.md", b"# Game code\n\nFrom game-code, v2.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nFrom nix, v2.\n");
    sandbox.commit()
}

#[test]
fn update_brings_every_template_to_the_new_commit() {
    let sandbox = with_game_code_and_nix();
    let commit = newer_versions(&sandbox);

    let reviewed = sandbox.run(&["update", "--dry-run"]);
    let written = sandbox.run(&["update", "--yes", &identifier_of(&reviewed)]);

    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    let review = stdout_of(&reviewed);
    assert!(
        review.contains("update templates game-code, nix (commit "),
        "{review}"
    );
    assert!(
        review.contains(&format!("-> {commit}, source local)")),
        "{review}"
    );
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    let claude = sandbox.read("CLAUDE.md");
    let expected =
        "# Mine\n\nMy notes.\n\n# Game code\n\nFrom game-code, v2.\n\n# Nix\n\nFrom nix, v2.\n";
    assert_eq!(claude, expected);
    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert_eq!(
        lock.matches(&format!("commit = \"{commit}\"")).count(),
        2,
        "{lock}"
    );
}

#[test]
fn one_template_comes_out_and_the_other_keeps_its_parts() {
    let sandbox = with_game_code_and_nix();

    let reviewed = sandbox.run(&["unapply", "--template", "nix", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    let written = sandbox.run(&["unapply", "--template", "nix", "--yes", &identifier]);

    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    let review = stdout_of(&reviewed);
    assert!(review.contains("unapply template nix (commit "), "{review}");
    assert!(review.contains("keeping template game-code"), "{review}");
    assert!(review.contains("restore    README.md"), "{review}");
    assert!(
        review.contains("remove     .claude/rules/nix.md"),
        "{review}"
    );
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert_eq!(sandbox.read("README.md"), MY_README);
    assert!(!sandbox.project().join(".claude/rules/nix.md").exists());
    assert_eq!(sandbox.read("CLAUDE.md"), format!("{MINE}\n{GAME_PART}"));
    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert!(lock.contains("name = \"game-code\""), "{lock}");
    assert!(!lock.contains("nix"), "{lock}");
}

#[test]
fn one_file_comes_out_as_in_0_6() {
    let sandbox = with_game_code_and_nix();
    let readme = sandbox.read("README.md");

    let written = sandbox.answering("y\n", &["unapply", "CLAUDE.md"]);

    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert_eq!(sandbox.read("CLAUDE.md"), MINE);
    assert_eq!(sandbox.read("README.md"), readme);
    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert!(!lock.contains("path = \"CLAUDE.md\""), "{lock}");
    assert!(lock.contains("name = \"nix\""), "{lock}");
}

#[test]
fn the_last_template_comes_out_with_everything_as_in_0_6() {
    let sandbox = with_game_code_and_nix();
    let nix_out = sandbox.answering("y\n", &["unapply", "--template", "nix"]);
    assert_eq!(exit_code(&nix_out), 0, "{}", stderr_of(&nix_out));

    let written = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert_eq!(sandbox.read("CLAUDE.md"), MINE);
    assert_eq!(sandbox.read("README.md"), MY_README);
    assert!(!sandbox.project().join(".ctxm").exists());
}

#[test]
fn every_template_comes_out_in_one_plan_keeping_the_owners_edit() {
    let sandbox = with_game_code_and_nix();
    let edited = sandbox
        .read("CLAUDE.md")
        .replace("My notes.", "My notes, edited.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    let before = sandbox.snapshot();

    let reviewed = sandbox.run(&["unapply", "--dry-run"]);
    let unwritten = sandbox.snapshot();
    let written = sandbox.run(&["unapply", "--yes", &identifier_of(&reviewed)]);

    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    assert_eq!(unwritten, before);
    let review = stdout_of(&reviewed);
    let heading = "unapply templates game-code, nix (commit ";
    assert!(review.contains(heading), "{review}");
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert!(stdout_of(&written).contains("nothing of ctxm is left"));
    assert_eq!(sandbox.read("CLAUDE.md"), "# Mine\n\nMy notes, edited.\n");
    assert_eq!(sandbox.read("README.md"), MY_README);
    assert!(!sandbox.project().join(".claude").exists());
    assert!(!sandbox.project().join(".ctxm").exists());
}

#[test]
fn a_template_the_project_does_not_have_is_refused_naming_it() {
    let sandbox = with_game_code_and_nix();
    let before = sandbox.snapshot();

    let refused = sandbox.run(&["unapply", "--template", "rust"]);

    assert_eq!(exit_code(&refused), 1);
    let error = stderr_of(&refused);
    assert!(error.contains("rust"), "{error}");
    assert!(error.contains("nothing was written"), "{error}");
    assert_eq!(sandbox.snapshot(), before);
}
