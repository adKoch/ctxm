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

/// A project locked by 0.7 whose lock pins `coding` to version 1.0 at the library's head, and
/// the tag `coding@1.0` then moved to a later commit: the sandbox, the recorded commit and the
/// later one.
fn pinned_to_a_moved_release() -> (ApplySandbox, String, String) {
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
    (sandbox, pinned, later)
}

/// Runs `command` with a Yes ready and expects exit 1 naming both `commits`, nothing written.
fn refused_naming(sandbox: &ApplySandbox, command: &[&str], commits: [&str; 2]) {
    let before = snapshot_of(sandbox.home());

    let output = sandbox.answering("y\n", command);

    let message = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{command:?}: {message}");
    let named = format!(
        "template `coding` is pinned to version 1.0 at commit `{}`",
        commits[0]
    );
    assert!(
        message.contains(&named) && message.contains(commits[1]),
        "{command:?}: {message}"
    );
    assert_eq!(snapshot_of(sandbox.home()), before, "{command:?} wrote");
}

/// catches: taking a template out reads the templates left at a version whose release now
/// names another commit, so a released version changes under the project, or the refusal
/// comes after a write.
#[test]
fn a_version_whose_release_moved_is_refused_by_unapplying_another_template() {
    let (sandbox, pinned, later) = pinned_to_a_moved_release();

    refused_naming(
        &sandbox,
        &["unapply", "--template", "nix"],
        [&pinned, &later],
    );
}

/// catches: `ctxm update` follows a tag moved since the project recorded it, moving the
/// template on from the moved release and recording its new commit (4C inspection r1, finding 1).
#[test]
fn a_version_whose_release_moved_is_refused_by_update() {
    let (sandbox, pinned, later) = pinned_to_a_moved_release();

    refused_naming(&sandbox, &["update"], [&pinned, &later]);
}

/// catches: `ctxm update` moves a template whose recorded release was deleted to an older
/// version left, silently, with no downgrade mark (4C inspection r1, finding 1).
#[test]
fn a_version_whose_release_is_gone_is_refused_by_update() {
    let sandbox = locked_by_0_7();
    let pinned = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&pinned, "coding", "0.9").at(100),
    );
    let lock = pinned_to_version(&sandbox.read(LOCK), "coding", "1.0");
    sandbox.project_file(LOCK, lock.as_bytes());

    refused_naming(&sandbox, &["update"], [&pinned, "coding@1.0"]);
}
