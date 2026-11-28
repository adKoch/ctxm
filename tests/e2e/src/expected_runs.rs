//! The runs most tests of a command make in a project of an `ApplySandbox`: a step that must
//! succeed (`ok`, or `agreed` when it asks), and a refusal that must leave the project as it was
//! (`refused`), or the whole home when the refusal had a Yes ready (`refused_despite_yes`).

use crate::apply_sandbox::{snapshot_of, ApplySandbox};
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// Runs `ctxm` in the project with an empty stdin; it must exit 0. Returns stdout.
pub fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// Runs `ctxm` in the project answering `y` to its question; it must exit 0. Returns stdout.
pub fn agreed(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.answering("y\n", arguments);
    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 0, "{arguments:?}: {stderr}");
    stdout_of(&output)
}

/// Runs `ctxm` in the project with an empty stdin: it must exit 1 and leave every file of the
/// project, `.ctxm/` included, as it was. Returns stderr.
pub fn refused(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let before = sandbox.snapshot();

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
    stderr_of(&output)
}

/// Runs `ctxm` in the project answering `y`, so a missed refusal would write: it must exit 1,
/// say `reason` on stderr, and leave every file of the home (the project, the registry, ctxm's
/// data) as it was.
pub fn refused_despite_yes(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let before = snapshot_of(sandbox.home());

    let output = sandbox.answering("y\n", arguments);

    let message = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{arguments:?}: {message}");
    assert!(message.contains(reason), "{arguments:?}: {message}");
    assert_eq!(snapshot_of(sandbox.home()), before, "{arguments:?} wrote");
}
