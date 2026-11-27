//! A lock's pins are outside input: another tool or person may edit `.ctxm/ctxm.lock`
//! (REQ-010 A1.4, network-security rules 1 and 13). A pin that reads as no pin is refused by
//! every command that reads the lock, naming the template, and a version whose release moved is
//! never read; each refusal exits 1 and writes nothing, in the project or the home.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::legacy_sandbox::locked_by_0_7;
use ctxm_e2e::lock_pins::pinned_to_version;
use ctxm_e2e::release_tags::{move_release, release, ReleaseTag};
use ctxm_e2e::released_templates::commit_template;

const LOCK: &str = ".ctxm/ctxm.lock";

/// Every command that reads the lock, each with a Yes ready for its question.
const READERS: [&[&str]; 4] = [
    &["status"],
    &["update"],
    &["unapply"],
    &["unapply", "--template", "nix"],
];

/// Runs every reader of the lock and expects each to refuse with exit 1, saying `expected`, and
/// to leave the home (the project and the registry in it) as it was.
fn refused_by_every_reader(sandbox: &ApplySandbox, expected: &str) {
    for reader in READERS {
        let before = snapshot_of(sandbox.home());

        let output = sandbox.answering("y\n", reader);

        let message = stderr_of(&output);
        assert_eq!(exit_code(&output), 1, "{reader:?}: {message}");
        assert!(message.contains(expected), "{reader:?}: {message}");
        assert_eq!(snapshot_of(sandbox.home()), before, "{reader:?} wrote");
    }
}

/// catches: a commit pin naming a branch, a tag, a revision or too few digits is followed, so
/// the pin could move with the library, or is refused only after something was written.
#[test]
fn a_commit_pin_that_is_no_commit_id_is_refused_by_every_command() {
    for hostile in ["main", "coding@1.0", "HEAD~1", "abc", "c0ffee1g"] {
        let sandbox = locked_by_0_7();
        let lock = sandbox
            .read(LOCK)
            .replacen(&sandbox.library.head(), hostile, 1);
        sandbox.project_file(LOCK, lock.as_bytes());

        refused_by_every_reader(&sandbox, "template `coding` in ctxm.lock: commit");
    }
}

/// catches: a version outside the grammar in the lock is read or repaired, or refused only
/// after something was written.
#[test]
fn a_malformed_version_in_the_lock_is_refused_by_every_command() {
    for malformed in ["2", "2.x", "2.0@x", "../1.0"] {
        let sandbox = locked_by_0_7();
        let lock = pinned_to_version(&sandbox.read(LOCK), "coding", malformed);
        sandbox.project_file(LOCK, lock.as_bytes());

        refused_by_every_reader(&sandbox, "template `coding` in ctxm.lock: version");
    }
}

/// catches: a lock of a format this ctxm does not know is read as far as it goes.
#[test]
fn a_lock_of_a_later_format_is_refused_by_every_command() {
    let sandbox = locked_by_0_7();
    let lock = sandbox.read(LOCK).replacen("version = 6", "version = 9", 1);
    sandbox.project_file(LOCK, lock.as_bytes());

    refused_by_every_reader(&sandbox, "format version 9");
}

/// catches: taking a template out reads the templates left at a version whose release now
/// names another commit, so a released version changes under the project, or the refusal
/// comes after a write.
#[test]
fn a_version_whose_release_moved_is_refused_by_unapplying_another_template() {
    let sandbox = locked_by_0_7();
    let pinned = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&pinned, "coding", "1.0").at(100),
    );
    let lock = pinned_to_version(&sandbox.read(LOCK), "coding", "1.0");
    sandbox.project_file(LOCK, lock.as_bytes());
    let later = commit_template(&sandbox.library, "coding", "work after 1.0");
    move_release(
        &sandbox.library,
        &ReleaseTag::on(&later, "coding", "1.0").at(200),
    );
    let before = snapshot_of(sandbox.home());

    let output = sandbox.answering("y\n", &["unapply", "--template", "nix"]);

    let message = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{message}");
    let named = format!("template `coding` is pinned to version 1.0 at commit `{pinned}`");
    assert!(
        message.contains(&named) && message.contains(&later),
        "{message}"
    );
    assert_eq!(snapshot_of(sandbox.home()), before);
}
