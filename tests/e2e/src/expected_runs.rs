//! The runs most tests of a command make in a project of an `ApplySandbox`: a step that must
//! succeed (`ok`, or `agreed` when it asks), and a refusal that must leave the project and the
//! library as they were (`refused`, or `refused_naming` when stderr must also say why), or the
//! whole home and the library when the refusal had a Yes ready (`refused_despite_yes`). The library sits outside the
//! home, so it is compared on its own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::apply_sandbox::{snapshot_of, ApplySandbox};
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// Every file of a folder ctxm may write in, and every file of the library, with their bytes.
type Snapshots = (BTreeMap<PathBuf, Vec<u8>>, BTreeMap<PathBuf, Vec<u8>>);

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
/// project, `.ctxm/` included, and of the library as it was. Returns stderr.
pub fn refused(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let before = snapshots(sandbox, sandbox.project());

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    assert_eq!(
        snapshots(sandbox, sandbox.project()),
        before,
        "{arguments:?}"
    );
    stderr_of(&output)
}

/// As `refused`, and stderr must say `reason`. Returns stderr.
pub fn refused_naming(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) -> String {
    let message = refused(sandbox, arguments);
    assert!(message.contains(reason), "{arguments:?}: {message}");
    message
}

/// Runs `ctxm` in the project answering `y`, so a missed refusal would write: it must exit 1,
/// say `reason` on stderr, and leave every file of the home (the project, the registry, ctxm's
/// data) and of the library as it was.
pub fn refused_despite_yes(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let before = snapshots(sandbox, sandbox.home());

    let output = sandbox.answering("y\n", arguments);

    let message = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{arguments:?}: {message}");
    assert!(message.contains(reason), "{arguments:?}: {message}");
    assert_eq!(
        snapshots(sandbox, sandbox.home()),
        before,
        "{arguments:?} wrote"
    );
}

/// The files of `folder` and of the sandbox's library.
pub fn snapshots(sandbox: &ApplySandbox, folder: &Path) -> Snapshots {
    (snapshot_of(folder), snapshot_of(sandbox.library.path()))
}
