//! What `ctxm update <template>[@<version>] [--commit <id>]` refuses (REQ-010 §3, A1.4;
//! network-security rules 1, 3, 13): hostile names, versions and commits, and a plan made before
//! the library moved. Each refusal exits 1 and writes nothing, in the project or the home.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::released_templates::{release_template, TemplateRelease};
use ctxm_e2e::update_pins_sandbox::{coding_at_2_1_b, planned};

/// Runs the command with a Yes ready and expects exit 1, saying `expected`, nothing written.
fn refused(sandbox: &ApplySandbox, arguments: &[&str], expected: &str) {
    let before = snapshot_of(sandbox.home());

    let output = sandbox.answering("y\n", arguments);

    let message = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{arguments:?}: {message}");
    assert!(message.contains(expected), "{arguments:?}: {message}");
    assert_eq!(snapshot_of(sandbox.home()), before, "{arguments:?} wrote");
}

/// catches: a name with a missing, dot or malformed version part is read as a template.
#[test]
fn a_name_with_a_bad_version_part_is_refused() {
    let sandbox = coding_at_2_1_b();
    for name in ["coding@", "coding@2.0@x", "coding@2"] {
        refused(
            &sandbox,
            &["update", name],
            "is not applied to this project",
        );
    }
    refused(&sandbox, &["update", "coding@.."], "is refused");
}

/// catches: the hint on why `@` did not read as a version is lost.
#[test]
fn the_refusal_says_when_a_last_part_is_no_version() {
    refused(
        &coding_at_2_1_b(),
        &["update", "coding@2.0@x"],
        "only when what follows its last `@` is a version",
    );
}

/// catches: a version the template was never released at moves it somewhere.
#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    refused(&coding_at_2_1_b(), &["update", "coding@9.9"], "9.9");
}

/// catches: a branch, a tag or a revision taken as a commit pin, so the pin could move.
#[test]
fn a_commit_that_is_no_commit_id_is_refused() {
    let sandbox = coding_at_2_1_b();
    for hostile in ["HEAD~1", "main", "coding@2.0", "HEAD"] {
        refused(
            &sandbox,
            &["update", "coding", "--commit", hostile],
            "no commit",
        );
    }
}

/// catches: a commit nobody has in the library is pinned.
#[test]
fn a_commit_the_library_lacks_is_refused() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    refused(
        &coding_at_2_1_b(),
        &["update", "coding", "--commit", id],
        "no commit",
    );
}

/// catches: a version and a commit together, one of them silently dropped.
#[test]
fn a_version_and_a_commit_together_are_refused() {
    let sandbox = coding_at_2_1_b();
    let head = sandbox.library.head();
    refused(
        &sandbox,
        &["update", "coding@2.0", "--commit", &head],
        "not both",
    );
}

/// catches: a template the project does not have is created by an update.
#[test]
fn a_template_not_applied_is_refused() {
    refused(&coding_at_2_1_b(), &["update", "rust"], "is not applied");
}

/// catches: `--commit` without a template is read, or `--all` taken with a template.
#[test]
fn a_commit_needs_a_template_and_all_takes_none() {
    let sandbox = coding_at_2_1_b();
    refused(&sandbox, &["update", "--commit", "abcd"], "--commit");
    refused(&sandbox, &["update", "coding", "--all", "nix"], "--all");
}

/// catches: a plan identifier from before a new release written after it.
#[test]
fn an_identifier_from_before_a_new_release_is_refused() {
    let sandbox = coding_at_2_1_b();
    release_template(&sandbox.library, &coding_release("3.0"));
    let identifier = planned(&sandbox, &["update", "coding"]);
    release_template(&sandbox.library, &coding_release("4.0"));

    refused(
        &sandbox,
        &["update", "coding", "--yes", &identifier],
        "plan",
    );
}

fn coding_release(version: &str) -> TemplateRelease<'_> {
    TemplateRelease {
        template: "coding",
        version,
        released_at: 900,
    }
}
