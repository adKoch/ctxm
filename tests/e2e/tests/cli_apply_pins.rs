//! `ctxm apply <template>[@<version>] [--commit <id>]` through the binary (REQ-010 A1.3, A1.4;
//! behaviours `choose-template-version`, `pin-template-to-commit`): a template applies at its
//! latest version, at one it names, or pinned to a commit, and a template added keeps the pins
//! the project has.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::{agreed, ok};
use ctxm_e2e::released_templates::{commit_template, release_each, CODING_AS_ACCEPTED};
use ctxm_e2e::update_pins_sandbox::LOCK;

/// `coding` released as 2.1-a, 2.1-b and 2.0 (the latest is 2.1-b).
fn released() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    sandbox
}

/// catches: a template applied with no version is read as the library is now, not at its latest.
#[test]
fn a_template_with_no_version_applies_at_its_latest() {
    let sandbox = released();
    commit_template(&sandbox.library, "coding", "work after 2.0");

    let review = sandbox.run(&["apply", "coding", "--dry-run"]);
    let written = agreed(&sandbox, &["apply", "coding"]);

    assert!(stdout_of(&review).contains("apply template coding@2.1-b (commit "));
    assert!(
        written.contains("Applied template coding@2.1-b at commit"),
        "{written}"
    );
    assert!(sandbox.read("coding.md").contains("As of 2.1-b"));
    assert!(sandbox.read(LOCK).contains("version = \"2.1-b\""));
}

/// catches: `@<version>` is dropped or read as part of the name, so another version is written.
#[test]
fn a_named_version_applies_at_that_version() {
    let sandbox = released();

    agreed(&sandbox, &["apply", "coding@2.0"]);

    assert!(sandbox.read("coding.md").contains("As of 2.0"));
    assert!(sandbox.read(LOCK).contains("version = \"2.0\""));
}

/// catches: `--commit` ignored, or a commit pin recorded as a version.
#[test]
fn a_commit_pin_applies_a_template_never_released_through_the_normal_question() {
    let sandbox = ApplySandbox::empty();
    let commit = commit_template(&sandbox.library, "nix", "its first commit");
    let before = snapshot_of(sandbox.home());

    let declined = sandbox.answering("n\n", &["apply", "nix", "--commit", &commit]);
    let unchanged = snapshot_of(sandbox.home()) == before;
    agreed(&sandbox, &["apply", "nix", "--commit", &commit]);

    assert_eq!(exit_code(&declined), 3, "{}", stderr_of(&declined));
    assert!(unchanged, "a declined apply wrote");
    let lock = sandbox.read(LOCK);
    assert!(lock.contains(&format!("commit = \"{commit}\"")), "{lock}");
    assert!(!lock.contains("\nversion = \""), "{lock}");
}

/// catches: a template added moves the templates the project has to the added one's pin.
#[test]
fn a_template_added_keeps_the_pins_of_the_others() {
    let sandbox = released();
    let nix = commit_template(&sandbox.library, "nix", "its first commit");
    agreed(&sandbox, &["apply", "coding@2.0"]);

    let review = sandbox.run(&["apply", "nix", "--commit", &nix, "--dry-run"]);
    agreed(&sandbox, &["apply", "nix", "--commit", &nix]);

    let review = stdout_of(&review);
    assert!(
        review.contains(&format!("each at its pin (coding@2.0, nix (commit {nix}))")),
        "{review}"
    );
    assert!(!review.contains("all at commit"), "{review}");
    assert!(sandbox.read("coding.md").contains("As of 2.0"));
    assert!(sandbox.read(LOCK).contains("version = \"2.0\""));
}

/// catches: the porcelain plan names another commit than the one the lock will record.
#[test]
fn the_porcelain_plan_names_the_release_commit() {
    let sandbox = released();
    let commits = release_commits(&sandbox);

    let plan = ok(
        &sandbox,
        &["--porcelain", "apply", "coding@2.0", "--dry-run"],
    );

    let record = plan
        .lines()
        .find(|line| line.starts_with("plan\t"))
        .expect("a plan record");
    let fields: Vec<&str> = record.split('\t').collect();
    assert_eq!(
        &fields[1..4],
        ["coding", "local", commits[2].as_str()],
        "{record}"
    );
}

/// The commits the accepted releases were made on, in the order they were made.
fn release_commits(sandbox: &ApplySandbox) -> Vec<String> {
    let tags = ["2.1-a", "2.1-b", "2.0"];
    let repository = sandbox.library.repository();
    let id = |tag: &&str| {
        let reference = repository.revparse_single(&format!("coding@{tag}^{{commit}}"));
        reference.expect("a tag").id().to_string()
    };
    tags.iter().map(id).collect()
}
