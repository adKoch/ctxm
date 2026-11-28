//! `ctxm status` lists the project's files whatever its library's state (REQ-010 f, g): a library
//! location that cannot be resolved, or a library whose releases cannot be read, leaves the
//! version facts out with a `note:` saying why, and the exit code is as it was before 0.8.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ctxm_e2e::cli_sandbox::{binary, exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::managed_project::{write_conflicted_project, ConflictedFiles};
use ctxm_e2e::release_tags::release_in_damaged_file;
use ctxm_e2e::update_pins_sandbox::coding_at_2_1_b;

const NOTE: &str = "note: version facts left out: ";

/// What `status` lists for the conflicted project, with or without facts.
const CONFLICTED_LISTING: &str = "template rust (commit c0ffee1, source local)\n\
                                  conflicted CLAUDE.md\n\
                                  unchanged  rustfmt.toml\n";

/// A sandbox whose `project/` was written by template `rust`, with `CLAUDE.md` conflicted.
fn conflicted_project() -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    let files = ConflictedFiles {
        paths: &["CLAUDE.md", "rustfmt.toml"],
        conflicted: &["CLAUDE.md"],
        content: b"one\ntwo\n",
    };
    write_conflicted_project(&project, &files);
    (sandbox, project)
}

/// Runs `ctxm -C <project> status` with only HOME set.
fn status_in(sandbox: &Sandbox, project: &Path) -> Output {
    let project = project.to_str().expect("a UTF-8 path");
    sandbox.run(&["-C", project, "status"])
}

/// `status` listed the conflicted project, exited 2, and said why on stderr in a note.
fn assert_listed_with_note(output: &Output, reason: &str) {
    assert_eq!(exit_code(output), 2, "{}", stderr_of(output));
    assert_eq!(stdout_of(output), CONFLICTED_LISTING);
    let note = stderr_of(output);
    assert!(note.starts_with(NOTE), "{note}");
    assert!(note.contains(reason), "{note}");
}

/// catches: a library location that cannot be resolved for want of a home refusing `status`
/// with exit 1, so a conflicted project exits 1 and its files are not listed.
#[test]
fn without_a_home_or_a_library_status_lists_a_conflicted_project_and_exits_2() {
    let (sandbox, project) = conflicted_project();

    let output = Command::new(binary())
        .arg("-C")
        .arg(&project)
        .arg("status")
        .env_clear()
        .current_dir(sandbox.home())
        .output()
        .expect("ctxm runs");

    assert_listed_with_note(&output, "cannot find the home directory");
}

/// catches: a config file that cannot be parsed refusing `status` with exit 1, so the
/// conflicted project's files are not listed.
#[test]
fn with_a_config_that_cannot_be_parsed_status_lists_the_project_and_exits_2() {
    let (sandbox, project) = conflicted_project();
    let config = sandbox.config_file();
    fs::create_dir_all(config.parent().expect("a folder")).expect("config folder");
    fs::write(&config, "library = [unclosed\n").expect("config written");

    let output = status_in(&sandbox, &project);

    assert_listed_with_note(&output, "config.toml");
}

/// catches: a config naming a relative library refusing `status` with exit 1, so the
/// conflicted project's files are not listed.
#[test]
fn with_a_relative_library_in_the_config_status_lists_the_project_and_exits_2() {
    let (sandbox, project) = conflicted_project();
    let config = sandbox.config_file();
    fs::create_dir_all(config.parent().expect("a folder")).expect("config folder");
    fs::write(&config, "library = \"relative/library\"\n").expect("config written");

    let output = status_in(&sandbox, &project);

    assert_listed_with_note(&output, "must be an absolute path");
}

/// catches: a library whose releases cannot be listed (a damaged tag file) refusing `status`
/// with exit 1 as a moved release is, instead of leaving the facts out with a note.
#[test]
fn a_library_whose_releases_cannot_be_read_leaves_the_facts_out_with_a_note() {
    let sandbox = coding_at_2_1_b();
    release_in_damaged_file(&sandbox.library, "coding", "2.1-b");
    let before = snapshots(&sandbox, sandbox.project());

    let output = sandbox.run(&["status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    assert!(
        stdout.starts_with("template coding@2.1-b (commit "),
        "{stdout}"
    );
    assert!(!stdout.contains("warning:"), "{stdout}");
    let notes: Vec<String> = stderr_of(&output)
        .lines()
        .filter(|line| line.starts_with(NOTE))
        .map(str::to_string)
        .collect();
    assert_eq!(notes.len(), 1, "{}", stderr_of(&output));
    assert!(
        notes[0].contains("\"coding@2.1-b\" marks no commit"),
        "{notes:?}"
    );
    assert_eq!(snapshots(&sandbox, sandbox.project()), before);
}
