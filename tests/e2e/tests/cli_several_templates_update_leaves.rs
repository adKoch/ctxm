//! `ctxm unapply --template` on a project with two templates (TSK-169, REQ-009 §6.2): the
//! template always leaves; a file only it wrote that the owner edited stays as the owner left it
//! and is no longer managed.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const GAME_CODE: &str = r#"[[entry]]
fragment = "game-code.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

const NIX: &str = r#"[[entry]]
fragment = "nix-readme.md"
target = "README.md"
"#;

/// A library with game-code writing CLAUDE.md and nix the owner's README.md; both applied.
fn with_game_code_and_nix() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("game-code", GAME_CODE);
    sandbox.template("nix", NIX);
    sandbox.fragment("game-code.md", b"# Game code\n\nFrom game-code.\n");
    sandbox.fragment("nix-readme.md", b"Readme of nix.\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Mine\n\nMy notes.\n");
    sandbox.project_file("README.md", b"My readme.\n");
    for template in ["game-code", "nix"] {
        let applied = sandbox.answering("y\n", &["apply", template]);
        assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    }
    sandbox
}

#[test]
fn a_template_whose_file_the_owner_edited_still_leaves() {
    let sandbox = with_game_code_and_nix();
    let edited = sandbox
        .read("README.md")
        .replace("Readme of nix.", "Readme, mine now.");
    sandbox.project_file("README.md", edited.as_bytes());

    let reviewed = sandbox.run(&["unapply", "--template", "nix", "--dry-run"]);
    let identifier = identifier_of(&reviewed);
    let written = sandbox.run(&["unapply", "--template", "nix", "--yes", &identifier]);

    assert_eq!(exit_code(&reviewed), 0, "{}", stderr_of(&reviewed));
    let review = stdout_of(&reviewed);
    assert!(review.contains("keep       README.md"), "{review}");
    assert!(
        review.contains("kept as it is; no longer managed"),
        "{review}"
    );
    assert_eq!(exit_code(&written), 0, "{}", stderr_of(&written));
    let after = stdout_of(&written);
    assert!(after.contains("the project no longer uses it"), "{after}");
    assert_eq!(sandbox.read("README.md"), edited);
    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert!(lock.contains("name = \"game-code\""), "{lock}");
    assert!(
        !lock.contains("nix") && !lock.contains("README.md"),
        "{lock}"
    );
}
