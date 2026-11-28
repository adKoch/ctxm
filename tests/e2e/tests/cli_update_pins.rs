//! `ctxm update <template>[@<version>] [--commit <id>]` through the binary (REQ-010 A1.3, A1.4;
//! behaviours `update-one-template`, `pin-template-to-commit`): one template alone, a named
//! version, an older one marked as a downgrade, and a commit.

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::agreed;
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};
use ctxm_e2e::update_pins_sandbox::{coding_at_2_1_b, planned, LOCK};

fn coding_pin(lock: &str) -> &str {
    let (_, rest) = lock
        .split_once("name = \"coding\"")
        .expect("coding in the lock");
    rest.split("[[").next().expect("a table")
}

/// catches: `update coding` moves every template, or leaves `coding` where it was.
#[test]
fn a_template_named_is_updated_alone() {
    let sandbox = coding_at_2_1_b();
    commit_template(&sandbox.library, "nix", "its second commit");
    let third = TemplateRelease {
        template: "coding",
        version: "3.0",
        released_at: 900,
    };
    release_template(&sandbox.library, &third);
    let nix_before = sandbox.read("nix.md");

    let out = agreed(&sandbox, &["update", "coding"]);

    assert!(out.contains("Updated template coding"), "{out}");
    assert!(coding_pin(&sandbox.read(LOCK)).contains("version = \"3.0\""));
    assert_eq!(sandbox.read("nix.md"), nix_before);
    assert!(sandbox.read("coding.md").contains("As of 3.0"));
}

/// catches: a named older version is not marked, or is written without the question.
#[test]
fn an_older_version_is_marked_a_downgrade_and_asked() {
    let sandbox = coding_at_2_1_b();

    let dry = sandbox.run(&["update", "coding@2.0", "--dry-run"]);

    let review = stdout_of(&dry);
    assert_eq!(exit_code(&dry), 0, "{}", stderr_of(&dry));
    assert!(review.contains("coding@2.1-b -> coding@2.0"), "{review}");
    assert!(review.contains("!! DOWNGRADE"), "{review}");
    let before = snapshot_of(sandbox.home());
    let declined = sandbox.answering("n\n", &["update", "coding@2.0"]);
    assert_eq!(exit_code(&declined), 3, "{}", stderr_of(&declined));
    assert_eq!(snapshot_of(sandbox.home()), before);
}

/// catches: a downgrade is written, or its pin recorded wrongly, once the user agrees.
#[test]
fn an_agreed_downgrade_pins_the_older_version() {
    let sandbox = coding_at_2_1_b();

    agreed(&sandbox, &["update", "coding@2.0"]);

    assert!(coding_pin(&sandbox.read(LOCK)).contains("version = \"2.0\""));
    assert!(sandbox.read("coding.md").contains("As of 2.0"));
}

/// catches: the porcelain review leaves a downgrade unmarked, so a script cannot tell.
#[test]
fn the_porcelain_review_marks_a_downgrade() {
    let sandbox = coding_at_2_1_b();

    let dry = sandbox.run(&["--porcelain", "update", "coding@2.0", "--dry-run"]);

    let records = stdout_of(&dry);
    assert!(records.contains("\nmark\tcoding\tdowngrade\n"), "{records}");
}

/// catches: a downgrade written by `--yes` with an identifier of another plan, or without one.
#[test]
fn a_downgrade_is_written_without_the_question_only_for_its_own_identifier() {
    let sandbox = coding_at_2_1_b();
    let identifier = planned(&sandbox, &["update", "coding@2.0"]);
    let before = snapshot_of(sandbox.home());

    let other = sandbox.run(&["update", "coding@2.1-a", "--yes", &identifier]);

    assert_eq!(exit_code(&other), 1, "{}", stderr_of(&other));
    assert_eq!(snapshot_of(sandbox.home()), before);
    let own = sandbox.run(&["update", "coding@2.0", "--yes", &identifier]);
    assert_eq!(exit_code(&own), 0, "{}", stderr_of(&own));
}

/// catches: a commit pin is recorded as a version or an abbreviation, or `--commit` ignored.
#[test]
fn a_template_is_pinned_to_a_commit() {
    let sandbox = coding_at_2_1_b();
    let commit = sandbox.library.head();

    let out = agreed(&sandbox, &["update", "coding", "--commit", &commit]);

    assert!(out.contains(&format!("commit {commit}")), "{out}");
    let pin = coding_pin(&sandbox.read(LOCK)).to_string();
    assert!(pin.contains(&format!("commit = \"{commit}\"")), "{pin}");
    assert!(!pin.contains("version ="), "{pin}");
}
