//! The two runs most tests of a command make in a project of an `ApplySandbox`: a step that
//! must succeed (`ok`) and a refusal that must leave the project as it was (`refused`).

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// Runs `ctxm` in the project with an empty stdin; it must exit 0. Returns stdout.
pub fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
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
