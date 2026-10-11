//! How a failure of the project files port reads. One variant per case.

use crate::history::ProjectError;

fn failure(path: &str, message: &str) -> (String, String) {
    (path.to_string(), message.to_string())
}

#[test]
fn a_read_failure_says_read_and_names_the_file() {
    let (path, message) = failure(".ctxm/ctxm.lock", "Permission denied (os error 13)");

    let error = ProjectError::ReadFailed { path, message };

    assert_eq!(
        error.to_string(),
        "could not read `.ctxm/ctxm.lock`: Permission denied (os error 13)"
    );
}

#[test]
fn a_write_failure_keeps_its_wording() {
    let (path, message) = failure("CLAUDE.md", "Permission denied (os error 13)");

    let error = ProjectError::Failed { path, message };

    assert_eq!(
        error.to_string(),
        "could not write `CLAUDE.md`, nothing was changed: Permission denied (os error 13)"
    );
}

#[test]
fn a_rollback_failure_keeps_its_wording() {
    let (path, message) = failure("CLAUDE.md", "No space left on device");

    let error = ProjectError::RollbackFailed { path, message };

    assert_eq!(
        error.to_string(),
        "could not write, and could not restore `CLAUDE.md`, which is left changed: No space left on device"
    );
}

#[test]
fn a_read_failure_escapes_the_path_and_the_reason_once() {
    let (path, message) = failure("a\u{1b}[31m.md", "bad \"name\"");

    let error = ProjectError::ReadFailed { path, message };

    assert_eq!(
        error.to_string(),
        "could not read `a\\u{1b}[31m.md`: bad \\\"name\\\""
    );
}
