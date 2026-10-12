//! `ctxm status` (TSK-030): each managed file's state against what ctxm wrote. The history is
//! built through the core, as no `apply` command exists yet.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::managed_project::{write_conflicted_project, write_managed_project, ConflictedFiles};

/// A sandbox whose `project/` holds what ctxm wrote for template `rust` at commit `c0ffee1`:
/// `CLAUDE.md`, `docs/notes.md` and `rustfmt.toml`, each holding "one\ntwo\n".
fn managed_project() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    let paths = ["CLAUDE.md", "docs/notes.md", "rustfmt.toml"];
    write_managed_project(&project, &paths, b"one\ntwo\n");
    (sandbox, project)
}

/// Runs `ctxm -C <project> <arguments>`.
fn run_in(sandbox: &Sandbox, project: &Path, arguments: &[&str]) -> Output {
    let project = project.to_str().expect("a UTF-8 path");
    let mut all = vec!["-C", project];
    all.extend_from_slice(arguments);
    sandbox.run(&all)
}

/// Every file under `folder` with its bytes, to show that nothing was written.
fn snapshot(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(folder).expect("a folder").map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            files.extend(snapshot(&path));
        } else {
            files.insert(path.clone(), fs::read(&path).expect("readable"));
        }
    }
    files
}

#[test]
fn status_names_the_template_and_lists_each_file_with_its_state() {
    let (sandbox, project) = managed_project();
    fs::write(project.join("CLAUDE.md"), "one\nmine\n").unwrap();
    fs::remove_file(project.join("docs/notes.md")).unwrap();

    let output = run_in(&sandbox, &project, &["status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = "template rust (commit c0ffee1, source local)\n\
                    modified   CLAUDE.md\n\
                    missing    docs/notes.md\n\
                    unchanged  rustfmt.toml\n";
    assert_eq!(stdout_of(&output), expected);
}

#[test]
fn porcelain_status_is_one_tab_separated_record_per_template_and_file() {
    let (sandbox, project) = managed_project();
    fs::write(project.join("CLAUDE.md"), "one\nmine\n").unwrap();
    fs::remove_file(project.join("docs/notes.md")).unwrap();

    let output = run_in(&sandbox, &project, &["--porcelain", "status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let expected = "applied\trust\tlocal\tc0ffee1\n\
                    file\tCLAUDE.md\tmodified\trust\n\
                    file\tdocs/notes.md\tmissing\trust\n\
                    file\trustfmt.toml\tunchanged\trust\n";
    assert_eq!(stdout_of(&output), expected);
}

/// `managed_project`, with `CLAUDE.md` recorded as conflicted and holding the markers.
fn conflicted_project() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    let files = ConflictedFiles {
        paths: &["CLAUDE.md", "docs/notes.md", "rustfmt.toml"],
        conflicted: &["CLAUDE.md"],
        content: b"one\ntwo\n",
    };
    write_conflicted_project(&project, &files);
    let marked =
        "one\n<<<<<<< ours\nmine\n||||||| original\ntwo\n=======\ntheirs\n>>>>>>> theirs\n";
    fs::write(project.join("CLAUDE.md"), marked).unwrap();
    (sandbox, project)
}

#[test]
fn a_conflicted_file_is_listed_as_conflicted_and_status_exits_2() {
    let (sandbox, project) = conflicted_project();
    let before = snapshot(&project);

    let output = run_in(&sandbox, &project, &["status"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    let expected = "template rust (commit c0ffee1, source local)\n\
                    conflicted CLAUDE.md\n\
                    unchanged  docs/notes.md\n\
                    unchanged  rustfmt.toml\n";
    assert_eq!(stdout_of(&output), expected);
    assert_eq!(snapshot(&project), before);
}

#[test]
fn porcelain_status_gives_the_conflicted_state_and_exits_2() {
    let (sandbox, project) = conflicted_project();

    let output = run_in(&sandbox, &project, &["--porcelain", "status"]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    let first_file = stdout_of(&output).lines().nth(1).unwrap().to_string();
    assert_eq!(first_file, "file\tCLAUDE.md\tconflicted\trust");
}

#[test]
fn a_folder_without_a_history_is_not_managed() {
    let sandbox = Sandbox::with_empty_home();

    let output = sandbox.run(&["status"]);

    assert_eq!(exit_code(&output), 1);
    assert!(stdout_of(&output).is_empty());
    assert!(
        stderr_of(&output).contains("is not managed by ctxm"),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn a_lock_that_cannot_be_read_is_named_and_nothing_changes() {
    let (sandbox, project) = managed_project();
    fs::write(project.join(".ctxm/ctxm.lock"), "version = 1\n[[nonsense").unwrap();
    let before = snapshot(&project);

    let output = run_in(&sandbox, &project, &["status"]);

    assert_eq!(exit_code(&output), 1);
    assert!(stderr_of(&output).starts_with("error: ctxm.lock is invalid"));
    assert_eq!(snapshot(&project), before);
}

#[test]
fn a_missing_rendered_copy_is_named_and_nothing_changes() {
    let (sandbox, project) = managed_project();
    fs::remove_file(project.join(".ctxm/rendered/rustfmt.toml")).unwrap();
    let before = snapshot(&project);

    let output = run_in(&sandbox, &project, &["status"]);

    assert_eq!(exit_code(&output), 1);
    let expected = "error: the rendered copy of `rustfmt.toml` is listed in ctxm.lock but missing \
                    from .ctxm/\n";
    assert_eq!(stderr_of(&output), expected);
    assert!(stdout_of(&output).is_empty());
    assert_eq!(snapshot(&project), before);
}

#[cfg(unix)]
#[test]
fn a_managed_file_replaced_by_a_symlink_is_reported_not_read_through() {
    let (sandbox, project) = managed_project();
    fs::remove_file(project.join("CLAUDE.md")).unwrap();
    std::os::unix::fs::symlink("rustfmt.toml", project.join("CLAUDE.md")).unwrap();

    let output = run_in(&sandbox, &project, &["status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let first_file = stdout_of(&output).lines().nth(1).unwrap().to_string();
    assert!(
        first_file.starts_with("unreadable CLAUDE.md: "),
        "{first_file}"
    );
    assert!(first_file.contains("symlink"), "{first_file}");
}
