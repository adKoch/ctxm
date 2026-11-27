//! What `ctxm template release` refuses through the binary (REQ-010 §3, A1.5;
//! `.claude/rules/network-security.md` 13 and 14, `.claude/rules/cli.md` 8): exit 1 with one
//! `error:` line, and the library folder byte for byte as it was, `.git` included, so nothing is
//! committed or tagged. What the process is given (stdin, stdout, the arguments' bytes, the
//! environment): `cli_template_release_streams.rs`.

use std::process::Output;

use ctxm_e2e::apply_sandbox::{identifier_of, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};

/// `coding` released at 2.0 on the library's last commit: nothing changed since.
fn coding_at_2_0() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let at_2_0 = TemplateRelease {
        template: "coding",
        version: "2.0",
        released_at: 100,
    };
    release_template(&sandbox.library, &at_2_0);
    sandbox
}

/// `coding` released at 2.0, then changed and committed: a release would be stored.
fn coding_changed_since_2_0() -> ApplySandbox {
    let sandbox = coding_at_2_0();
    commit_template(&sandbox.library, "coding", "work after 2.0");
    sandbox
}

/// Runs `template release` with `y` on stdin and checks it is refused with `reason` on its one
/// `error:` line, the library as it was.
fn assert_refused(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let before = snapshot_of(sandbox.library.path());
    let output = sandbox.answering("y\n", &[&["template", "release"], arguments].concat());
    assert_one_error(&output, reason);
    assert_eq!(snapshot_of(sandbox.library.path()), before, "{arguments:?}");
}

fn assert_one_error(output: &Output, reason: &str) {
    assert_eq!(exit_code(output), 1, "{}", stderr_of(output));
    let stderr = stderr_of(output);
    let errors: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(errors.len(), 1, "{stderr}");
    assert!(errors[0].contains(reason), "{stderr}");
}

// catches: a release with no change tagged, or refused with exit 2, the code for conflicts left
// (REQ-010 §3, A1.5, D5).
#[test]
fn a_release_with_nothing_changed_is_refused_with_exit_one() {
    let sandbox = coding_at_2_0();
    let reason = "`coding` has not changed since `coding@2.0`, so there is nothing to release";
    assert_refused(&sandbox, &["coding", "3.0"], reason);
}

// catches: a released version tagged again or moved, written as itself or as a version that
// reads as it (REQ-010 §3; main's decision on 3E).
#[test]
fn a_version_the_template_has_or_one_that_reads_as_it_is_refused() {
    let sandbox = coding_changed_since_2_0();
    assert_refused(&sandbox, &["coding", "2.0"], "already released");
    let reads_as = "`coding@2.0.0` reads as the released `coding@2.0`";
    assert_refused(&sandbox, &["coding", "2.0.0"], reads_as);
}

// catches: a version from the command line that is no version reaching the tag's name: a path
// step, a folder, a second `@`, or nothing at all.
#[test]
fn a_malformed_version_is_refused() {
    let sandbox = coding_changed_since_2_0();
    for version in ["..", "2.0/x", "@", "", "coding@3.0"] {
        let reason = format!("version `{version}` is refused");
        assert_refused(&sandbox, &["coding", version], &reason);
    }
}

// catches: a template whose release name git cannot hold as a tag refused as a failure to
// write the library, or after the commit, instead of 3E's named refusal naming the template
// and why (`NameRefusal::ReferenceRules`, `BesideTag`).
#[test]
fn a_name_the_library_cannot_use_in_a_release_is_refused_naming_it_and_why() {
    let sandbox = ApplySandbox::empty();
    sandbox.template("a..b", "");
    sandbox.template("group/inner", "");
    let commit = sandbox.commit();
    let repository = sandbox.library.repository();
    let target = repository.revparse_single(&commit).expect("the commit");
    let tag = repository.tag_lightweight("group", &target, false);
    tag.expect("a tag that is no release");

    let rules = "release named `a..b@1.0`: git's rules for a tag name refuse it";
    assert_refused(&sandbox, &["a..b", "1.0"], rules);
    let beside = "release named `group/inner@1.0`: it would sit beside the tag `group`";
    assert_refused(&sandbox, &["group/inner", "1.0"], beside);
}

// catches: a `--yes` identifier from a dry run before the library changed releasing what the
// owner never reviewed (`.claude/rules/cli.md` 8).
#[test]
fn a_yes_identifier_from_before_a_library_change_is_refused() {
    let sandbox = coding_changed_since_2_0();
    let dry_run = sandbox.run(&["template", "release", "coding", "3.0", "--dry-run"]);
    let identifier = identifier_of(&dry_run);
    commit_template(&sandbox.library, "coding", "more work");

    let stale = ["coding", "3.0", "--yes", &identifier];
    assert_refused(&sandbox, &stale, "the library changed since the dry run");
}
