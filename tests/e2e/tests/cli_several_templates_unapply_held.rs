//! `ctxm unapply --template` while another template's file is held (REQ-009 §6.2): a file the
//! template that stays dropped, after the owner edited it, is held again by the re-plan and
//! still managed, so the review gives `update`'s note, never "no longer managed".

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// `update`'s note for a file a template no longer has, the one the review gives here too (the
/// owner: "Same as update").
const HELD_NOTE: &str = "no longer in the template: kept as it is (edited or deleted here)";

const GAME_CODE: &str = r#"[[entry]]
fragment = "game-code.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

const NIX: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "nix-readme.md"
target = "README.md"
"#;

const NIX_WITHOUT_README: &str = r#"[[entry]]
fragment = "nix.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

/// `[game-code, nix]` applied over the owner's README.md, which nix wrote; the owner edits it,
/// nix drops it at a newer commit and the update holds it, still managed by nix.
fn with_nixs_readme_held() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game-code.md", b"# Game code\n\nFrom game-code.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    sandbox.fragment("nix-readme.md", b"Readme of nix.\n");
    sandbox.commit();
    sandbox.project_file("README.md", b"My readme.\n");
    applied(&sandbox, &["apply", "game-code"]);
    applied(&sandbox, &["apply", "nix"]);
    sandbox.project_file("README.md", b"Readme, mine now.\n");
    sandbox.template("nix", NIX_WITHOUT_README);
    sandbox.commit();
    applied(&sandbox, &["update"]);
    sandbox
}

/// Reviews the command with `--dry-run`, then writes it with the identifier shown.
fn applied(sandbox: &ApplySandbox, command: &[&str]) {
    let reviewed = sandbox.run(&[command, &["--dry-run"]].concat());
    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    let identifier = identifier_of(&reviewed);
    let written = sandbox.run(&[command, &["--yes", &identifier]].concat());
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
}

#[test]
fn a_held_file_gets_updates_note_in_the_review_and_stays_managed_after_the_write() {
    // catches: the review saying "kept as it is; no longer managed" for a file the lock still
    // names, because it never read the history after the plan; or the held file leaving the lock
    // when the other template is taken out.
    let sandbox = with_nixs_readme_held();
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("README.md"));

    let reviewed = sandbox.run(&["unapply", "--template", "game-code", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    let written = sandbox.run(&["unapply", "--template", "game-code", "--yes", &identifier]);

    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    let review = stdout_of(&reviewed);
    assert!(review.contains("keep       README.md"), "{review}");
    assert!(review.contains(HELD_NOTE), "{review}");
    assert!(!review.contains("no longer managed"), "{review}");
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    assert_eq!(sandbox.read("README.md"), "Readme, mine now.\n");
    assert!(sandbox.read(".ctxm/ctxm.lock").contains("README.md"));
}
