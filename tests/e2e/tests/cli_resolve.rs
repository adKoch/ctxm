//! `ctxm resolve <file>` (TSK-039): a conflict is marked done only once the user removed the
//! markers ctxm wrote, and only the lock changes. The conflicted history is written through the
//! core (`managed_project`), as an update would leave it.

use std::fs;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::managed_project::{write_conflicted_project, ConflictedFiles};

const MARKED: &str = "# Rules\n<<<<<<< ours\nUse make.\n||||||| original\nUse cargo.\n=======\n\
                      Use nix.\n>>>>>>> theirs\n";

/// A project where an update left `CLAUDE.md` and `docs/notes.md` conflicted, both holding the
/// markers, and `rustfmt.toml` clean.
fn conflicted_project() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let files = ConflictedFiles {
        paths: &["CLAUDE.md", "docs/notes.md", "rustfmt.toml"],
        conflicted: &["CLAUDE.md", "docs/notes.md"],
        content: b"# Rules\nUse nix.\n",
    };
    write_conflicted_project(sandbox.project(), &files);
    sandbox.project_file("CLAUDE.md", MARKED.as_bytes());
    sandbox.project_file("docs/notes.md", MARKED.as_bytes());
    sandbox
}

fn lock_of(sandbox: &ApplySandbox) -> String {
    sandbox.read(".ctxm/ctxm.lock")
}

#[test]
fn a_fixed_file_is_resolved_and_only_the_lock_changes() {
    let sandbox = conflicted_project();
    sandbox.project_file("CLAUDE.md", b"# Rules\nUse make and nix.\n");
    let mut before = sandbox.snapshot();

    let output = sandbox.run(&["resolve", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    let expected = "resolved CLAUDE.md\n1 conflicted file is left; `ctxm status` lists it\n";
    assert_eq!(stdout_of(&output), expected);
    let mut after = sandbox.snapshot();
    let lock = sandbox.project().join(".ctxm/ctxm.lock");
    assert_ne!(after.remove(&lock), before.remove(&lock));
    assert_eq!(after, before, "only the lock changes");
    let status = sandbox.run(&["status"]);
    let listed = "conflicted docs/notes.md\nunchanged  rustfmt.toml\n";
    assert!(stdout_of(&status).ends_with(&format!("modified   CLAUDE.md\n{listed}")));
}

#[test]
fn resolving_the_last_conflict_exits_zero_and_status_has_none() {
    let sandbox = conflicted_project();
    sandbox.project_file("CLAUDE.md", b"fixed\n");
    sandbox.project_file("docs/notes.md", b"fixed\n");
    assert_eq!(exit_code(&sandbox.run(&["resolve", "CLAUDE.md"])), 2);

    let output = sandbox.run(&["--porcelain", "resolve", "docs/notes.md"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(stdout_of(&output), "resolved\tdocs/notes.md\t0\n");
    assert!(
        !lock_of(&sandbox).contains("conflicted"),
        "{}",
        lock_of(&sandbox)
    );
    assert_eq!(exit_code(&sandbox.run(&["status"])), 0);
}

#[test]
fn a_file_with_markers_left_is_refused_naming_the_file_and_line() {
    let sandbox = conflicted_project();
    sandbox.project_file(
        "CLAUDE.md",
        b"# Rules\nUse make.\n=======\nUse nix.\n>>>>>>> theirs\n",
    );
    let before = sandbox.snapshot();

    let output = sandbox.run(&["resolve", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 1);
    let expected =
        "error: `CLAUDE.md` still holds the conflict marker `>>>>>>> theirs` on line 5; \
                    fix the conflict and remove its markers, then run `ctxm resolve` again\n";
    assert_eq!(stderr_of(&output), expected);
    assert!(stdout_of(&output).is_empty());
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn refusals_name_why_and_write_nothing() {
    let sandbox = conflicted_project();
    sandbox.project_file("rustfmt.toml", b"edited\n");
    let cases = [
        (
            "rustfmt.toml",
            "error: `rustfmt.toml` is not conflicted; there is nothing to resolve\n",
        ),
        (
            "nope.md",
            "error: `nope.md` is not a file ctxm manages in this project\n",
        ),
        (
            "./CLAUDE.md",
            "error: `./CLAUDE.md` is not a file ctxm manages in this project\n",
        ),
    ];
    for (file, expected) in cases {
        let before = sandbox.snapshot();

        let output = sandbox.run(&["resolve", file]);

        assert_eq!(exit_code(&output), 1, "{file}");
        assert_eq!(stderr_of(&output), expected);
        assert_eq!(sandbox.snapshot(), before, "{file}");
    }
}

#[test]
fn a_folder_without_a_history_is_refused_and_nothing_is_written() {
    let sandbox = ApplySandbox::empty();
    sandbox.project_file("CLAUDE.md", b"mine\n");
    let before = sandbox.snapshot();

    let output = sandbox.run(&["resolve", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 1);
    assert!(
        stderr_of(&output).contains("is not managed by ctxm"),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn a_conflicted_file_the_user_deleted_can_be_resolved() {
    let sandbox = conflicted_project();
    sandbox.project_file("docs/notes.md", b"fixed\n");
    fs::remove_file(sandbox.project().join("CLAUDE.md")).unwrap();

    let output = sandbox.run(&["resolve", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    assert!(!sandbox.project().join("CLAUDE.md").exists());
}

#[cfg(unix)]
#[test]
fn a_conflicted_file_replaced_by_a_symlink_is_refused_not_read_through() {
    let sandbox = conflicted_project();
    let link = sandbox.project().join("CLAUDE.md");
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("rustfmt.toml", &link).unwrap();
    let lock = lock_of(&sandbox);

    let output = sandbox.run(&["resolve", "CLAUDE.md"]);

    assert_eq!(exit_code(&output), 1);
    let stderr = stderr_of(&output);
    assert!(
        stderr.starts_with("error: cannot check for conflict markers: "),
        "{stderr}"
    );
    assert!(stderr.contains("symlink"), "{stderr}");
    assert_eq!(lock_of(&sandbox), lock);
}
