//! `ctxm status`, the registry and `ctxm update --all` for a project with two templates
//! (TSK-166, REQ-009 §2a.4, §2a.5): status lists every template and which templates each file
//! belongs to, the registry lists the project under each, and `update --all` plans it once.

use std::fs;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::registry;

const GAME_CODE: &str = r#"[[entry]]
fragment = "game-code.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "game-rule.md"
target = "game.md"
"#;

const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "nix-notes.md"
target = "nix.md"
"#;

/// The other project, beside `project`, which uses only nix.
const NIX_ONLY: &str = "nix-only";

/// A library with game-code and nix, both writing CLAUDE.md; `project` got game-code, then nix.
fn with_game_code_then_nix() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game-code.md", b"# Game code\n\nFrom game-code.\n");
    sandbox.fragment("game-rule.md", b"Rule of game-code.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nFrom nix.\n");
    sandbox.fragment("nix-notes.md", b"Notes of nix.\n");
    sandbox.commit();
    for template in ["game-code", "nix"] {
        let applied = sandbox.answering("y\n", &["apply", template]);
        assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    }
    sandbox
}

/// Applies nix alone to `<home>/nix-only`.
fn with_a_nix_only_project(sandbox: &ApplySandbox) {
    let folder = sandbox.home().join(NIX_ONLY);
    fs::create_dir_all(&folder).expect("project folder");
    let applied = sandbox.answering_in(&folder, "y\n", &["apply", "nix"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
}

/// The absolute path the registry records (the home with symlinks resolved).
fn registered(sandbox: &ApplySandbox, name: &str) -> String {
    let home = fs::canonicalize(sandbox.home()).expect("the home exists");
    let path = home.join(name);
    path.to_str().expect("a UTF-8 path").to_string()
}

#[test]
fn status_lists_both_templates_and_the_templates_of_each_file() {
    let sandbox = with_game_code_then_nix();
    let commit = sandbox.library.head();

    let output = sandbox.run(&["status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = format!(
        "template game-code (commit {commit}, source local)\n\
         template nix (commit {commit}, source local)\n\
         warning: `game-code` was never released; the project uses it at commit `{commit}`\n\
         warning: `nix` was never released; the project uses it at commit `{commit}`\n\
         unchanged  CLAUDE.md (game-code, nix)\n\
         unchanged  game.md (game-code)\n\
         unchanged  nix.md (nix)\n"
    );
    assert_eq!(stdout_of(&output), expected);
}

#[test]
fn porcelain_status_gives_each_file_its_templates_in_trailing_fields() {
    let sandbox = with_game_code_then_nix();
    let commit = sandbox.library.head();

    let output = sandbox.run(&["--porcelain", "status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = format!(
        "applied\tgame-code\tlocal\t{commit}\n\
         applied\tnix\tlocal\t{commit}\n\
         version-warning\tunreleased\tgame-code\t{commit}\n\
         version-warning\tunreleased\tnix\t{commit}\n\
         file\tCLAUDE.md\tunchanged\tgame-code\tnix\n\
         file\tgame.md\tunchanged\tgame-code\n\
         file\tnix.md\tunchanged\tnix\n"
    );
    let stdout = stdout_of(&output);
    let (library, records) = stdout.split_once('\n').expect("a library record first");
    assert!(library.starts_with("library\tenvironment\t"), "{stdout}");
    assert_eq!(records, expected);
}

#[test]
fn the_registry_lists_the_project_under_each_template_until_one_comes_out() {
    let sandbox = with_game_code_then_nix();
    let project = registered(&sandbox, "project");
    let both =
        format!("version = 1\n\n[templates]\ngame-code = [\"{project}\"]\nnix = [\"{project}\"]\n");
    assert_eq!(registry(&sandbox), both);

    let nix_out = sandbox.answering("y\n", &["unapply", "--template", "nix"]);

    assert_eq!(exit_code(&nix_out), 0, "{}", stderr_of(&nix_out));
    let game_code_only = format!("version = 1\n\n[templates]\ngame-code = [\"{project}\"]\n");
    assert_eq!(registry(&sandbox), game_code_only);
}

#[test]
fn update_all_plans_each_project_once_and_the_one_with_two_templates_with_both() {
    let sandbox = with_game_code_then_nix();
    with_a_nix_only_project(&sandbox);
    sandbox.fragment("nix.md", b"# Nix\n\nFrom nix, v2.\n");
    sandbox.commit();

    let output = sandbox.answering_in(sandbox.home(), "", &["update", "--all", "nix", "--dry-run"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let review = stdout_of(&output);
    for name in [NIX_ONLY, "project"] {
        let heading = format!("project {}\n", registered(&sandbox, name));
        assert_eq!(review.matches(&heading).count(), 1, "{review}");
    }
    assert_eq!(
        review.matches("update templates game-code, nix (").count(),
        1,
        "{review}"
    );
    assert_eq!(
        review.matches("update template nix (").count(),
        1,
        "{review}"
    );
}
