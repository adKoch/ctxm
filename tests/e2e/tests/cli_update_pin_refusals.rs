//! What `ctxm update <template>[@<version>] [--commit <id>]` refuses (REQ-010 §3, A1.4;
//! network-security rules 1, 3, 13): hostile names, versions and commits, and a plan made before
//! the library moved. Each refusal exits 1 and writes nothing, in the project or the home.

use ctxm_e2e::expected_runs::refused_despite_yes;
use ctxm_e2e::released_templates::{release_template, TemplateRelease};
use ctxm_e2e::update_pins_sandbox::{coding_at_2_1_b, planned};

/// catches: a name with a missing, dot or malformed version part is read as a template.
#[test]
fn a_name_with_a_bad_version_part_is_refused() {
    let sandbox = coding_at_2_1_b();
    for name in ["coding@", "coding@2.0@x", "coding@2"] {
        refused_despite_yes(
            &sandbox,
            &["update", name],
            "is not applied to this project",
        );
    }
    refused_despite_yes(
        &sandbox,
        &["update", "coding@.."],
        "template name `coding@..` is refused: a path segment ends in a dot or a space",
    );
}

/// catches: the hint on why `@` did not read as a version is lost.
#[test]
fn the_refusal_says_when_a_last_part_is_no_version() {
    refused_despite_yes(
        &coding_at_2_1_b(),
        &["update", "coding@2.0@x"],
        "only when what follows its last `@` is a version",
    );
}

/// catches: a version the template was never released at moves it somewhere.
#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    refused_despite_yes(&coding_at_2_1_b(), &["update", "coding@9.9"], "9.9");
}

/// catches: a branch, a tag or a revision taken as a commit pin, so the pin could move.
#[test]
fn a_commit_that_is_no_commit_id_is_refused() {
    let sandbox = coding_at_2_1_b();
    for hostile in ["HEAD~1", "main", "coding@2.0", "HEAD"] {
        refused_despite_yes(
            &sandbox,
            &["update", "coding", "--commit", hostile],
            &format!("template `coding`: the library holds no commit `{hostile}`"),
        );
    }
}

/// catches: a commit nobody has in the library is pinned.
#[test]
fn a_commit_the_library_lacks_is_refused() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    refused_despite_yes(
        &coding_at_2_1_b(),
        &["update", "coding", "--commit", id],
        &format!("template `coding`: the library holds no commit `{id}`"),
    );
}

/// catches: a version and a commit together, one of them silently dropped.
#[test]
fn a_version_and_a_commit_together_are_refused() {
    let sandbox = coding_at_2_1_b();
    let head = sandbox.library.head();
    refused_despite_yes(
        &sandbox,
        &["update", "coding@2.0", "--commit", &head],
        "not both",
    );
}

/// catches: a template the project does not have is created by an update.
#[test]
fn a_template_not_applied_is_refused() {
    refused_despite_yes(&coding_at_2_1_b(), &["update", "rust"], "is not applied");
}

/// catches: `--commit` without a template is read, or `--all` taken with a template.
#[test]
fn a_commit_needs_a_template_and_all_takes_none() {
    let sandbox = coding_at_2_1_b();
    refused_despite_yes(
        &sandbox,
        &["update", "--commit", "abcd"],
        "required arguments were not provided: <TEMPLATE[@VERSION]>",
    );
    refused_despite_yes(
        &sandbox,
        &["update", "coding", "--all", "nix"],
        "cannot be used with '--all",
    );
}

/// catches: a plan identifier from before a new release written after it.
#[test]
fn an_identifier_from_before_a_new_release_is_refused() {
    let sandbox = coding_at_2_1_b();
    release_template(&sandbox.library, &coding_release("3.0"));
    let identifier = planned(&sandbox, &["update", "coding"]);
    release_template(&sandbox.library, &coding_release("4.0"));

    refused_despite_yes(
        &sandbox,
        &["update", "coding", "--yes", &identifier],
        "changed since the dry run",
    );
}

fn coding_release(version: &str) -> TemplateRelease<'_> {
    TemplateRelease {
        template: "coding",
        version,
        released_at: 900,
    }
}
