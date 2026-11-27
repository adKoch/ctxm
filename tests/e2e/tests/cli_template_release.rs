//! `ctxm template release` through the binary (REQ-010 §2.2, A1.1; behaviour `release-template`):
//! the review of what changed since the latest version, the question, `--dry-run` and `--yes`,
//! and the records for scripts. The refusals: `cli_template_release_refusals.rs`.

use ctxm_e2e::apply_sandbox::{identifier_of, snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::released_templates::{
    commit_template, release_template, versions_listed, TemplateRelease,
};

const RELEASE_3_0: [&str; 4] = ["template", "release", "coding", "3.0"];

/// REQ-010's "coding with changes since coding@2": `coding` released at 2.0, then its fragment
/// changed and committed.
fn coding_changed_since_2_0() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let at_2_0 = TemplateRelease {
        template: "coding",
        version: "2.0",
        released_at: 100,
    };
    release_template(&sandbox.library, &at_2_0);
    commit_template(&sandbox.library, "coding", "work after 2.0");
    sandbox
}

// catches: the acceptance "a template is released" broken through the binary: the review not
// naming what changed since coding@2.0, or no `coding@3.0` after the owner's yes.
#[test]
fn a_template_is_released_after_its_review_and_a_yes() {
    let sandbox = coding_changed_since_2_0();

    let output = sandbox.answering("y\n", &RELEASE_3_0);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let review = "release template coding at 3.0 (since coding@2.0)\n\
                  modify     fragment coding/notes.md\nplan ";
    assert!(stdout.contains(review), "{stdout}");
    let released = format!("Released coding@3.0 at commit {}.", sandbox.library.head());
    assert!(stdout.contains(&released), "{stdout}");
    assert_eq!(versions_listed(&sandbox.library, "coding"), ["3.0", "2.0"]);
}

// catches: a dry run that writes, or the identifier it printed asking again or refused
// (`.claude/rules/cli.md` 8).
#[test]
fn a_dry_run_writes_nothing_and_its_identifier_releases_without_a_question() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());

    let dry_run = sandbox.run(&[&RELEASE_3_0[..], &["--dry-run"]].concat());
    assert_eq!(exit_code(&dry_run), 0, "{}", stderr_of(&dry_run));
    assert_eq!(snapshot_of(sandbox.library.path()), before);
    let identifier = identifier_of(&dry_run);
    let released = sandbox.run(&[&RELEASE_3_0[..], &["--yes", &identifier]].concat());

    assert_eq!(exit_code(&released), 0, "{}", stderr_of(&released));
    assert!(!stderr_of(&released).contains("Release coding@3.0?"));
    assert_eq!(versions_listed(&sandbox.library, "coding"), ["3.0", "2.0"]);
}

// catches: `d` releasing, or showing no diff of the changed fragment before asking again.
#[test]
fn d_shows_the_diff_since_the_latest_version_and_asks_again() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());

    let output = sandbox.answering("d\nn\n", &RELEASE_3_0);

    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let diff = "--- a/coding/notes.md\n+++ b/coding/notes.md\n";
    assert!(stdout.contains(diff), "{stdout}");
    assert!(
        stdout.contains("-As of 2.0.\n+As of work after 2.0.\n"),
        "{stdout}"
    );
    assert_eq!(stderr_of(&output).matches("Release coding@3.0?").count(), 2);
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

// catches: the records of a release changing their fields or order, a first release's `since`
// not empty, or a file's executable mark missing (`.claude/rules/cli.md` 4; `docs/cli.md`).
#[test]
fn porcelain_gives_the_release_its_files_and_the_stored_release() {
    let sandbox = ApplySandbox::empty();
    sandbox.template(
        "kit",
        "[[entry]]\nfragment = \"kit/run.sh\"\ntarget = \"run.sh\"\n",
    );
    sandbox.executable_fragment("kit/run.sh", b"#!/bin/sh\n");
    sandbox.commit();

    let arguments = ["--porcelain", "template", "release", "kit", "1.0"];
    let output = sandbox.answering("y\n", &arguments);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let records: Vec<&str> = stdout.lines().skip(1).collect();
    let identifier = records[0].rsplit('\t').next().expect("a field");
    let expected = [
        format!("release\tkit\t1.0\t\t{identifier}"),
        "release-file\ttemplate\ttemplate.toml\tcreate\tplain".to_string(),
        "release-file\tfragment\tkit/run.sh\tcreate\texecutable".to_string(),
        format!("released\tkit\t1.0\t{}", sandbox.library.head()),
    ];
    assert_eq!(records, expected);
    assert_eq!(identifier.len(), 64, "{stdout}");
}
