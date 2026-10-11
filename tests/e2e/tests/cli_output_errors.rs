//! What `ctxm` does when its output cannot be written (TSK-027): exit code 1, never a panic.

#[path = "cli_support.rs"]
mod support;

use std::process::{Command, Stdio};

use ctxm_e2e::library_repo::LibraryRepo;
use support::{binary, exit_code, stderr_of};

/// A library whose `templates` listing is far larger than a pipe buffer (64 KiB).
fn large_library() -> LibraryRepo {
    let library = LibraryRepo::init();
    for number in 0..4000 {
        let name = format!("template-with-a-long-name-for-the-listing-{number:05}");
        library.write(&format!("local/templates/{name}/template.toml"), b"");
    }
    library.commit_all("many templates");
    library
}

fn templates_command(library: &LibraryRepo) -> Command {
    let mut command = Command::new(binary());
    command
        .args(["--porcelain", "templates"])
        .env_clear()
        .env("CTXM_LIBRARY", library.path());
    command
}

#[test]
fn a_reader_that_closes_the_pipe_ends_the_command_quietly_with_one() {
    let library = large_library();
    let mut child = templates_command(&library)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("ctxm runs");
    drop(child.stdout.take());
    let output = child.wait_with_output().expect("ctxm ends");
    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert_eq!(stderr_of(&output).trim(), "");
}

#[test]
fn help_that_cannot_be_written_is_not_a_success() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let output = Command::new(binary())
        .arg("--help")
        .env_clear()
        .stdout(full)
        .output()
        .expect("ctxm runs");
    assert_eq!(exit_code(&output), 1);
}

#[test]
fn an_unwritable_stdout_is_an_error_with_exit_one() {
    let library = large_library();
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full");
    let output = templates_command(&library)
        .stdout(full)
        .output()
        .expect("ctxm runs");
    assert_eq!(exit_code(&output), 1);
    assert!(stderr_of(&output).contains("error: cannot write the output"));
}
