//! The `ctxm` binary: `--version`, `--help` (TSK-001) and `ctxm version` (TSK-126).

use std::process::{Command, Output};

use ctxm_e2e::cli_sandbox::{binary, exit_code, stderr_of, stdout_of, Sandbox};

fn run(arguments: &[&str]) -> Output {
    Command::new(binary())
        .args(arguments)
        .output()
        .expect("ctxm runs")
}

#[test]
fn version_prints_the_workspace_version() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    assert_eq!(stdout_of(&output).trim(), "ctxm 0.6.0");
}

#[test]
fn help_describes_the_command_and_exits_ok() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    let help = stdout_of(&output);
    assert!(help.contains("Usage: ctxm"), "{help}");
    assert!(help.contains("--version"), "{help}");
}

#[test]
fn the_version_command_prints_what_the_version_flag_prints_and_writes_nothing() {
    let sandbox = Sandbox::with_empty_home();
    let flag = sandbox.run(&["--version"]);
    let command = sandbox.run(&["version"]);
    assert_eq!(exit_code(&command), 0, "{}", stderr_of(&command));
    assert_eq!(command.stdout, flag.stdout);
    assert_eq!(stderr_of(&command), "");
    let left = std::fs::read_dir(sandbox.home())
        .expect("home readable")
        .count();
    assert_eq!(left, 0, "ctxm version wrote into an empty folder");
}

#[test]
fn the_version_command_is_listed_in_the_help_with_its_usage() {
    let help = stdout_of(&run(&["help"]));
    let line = help
        .lines()
        .find(|line| line.trim_start().starts_with("version "));
    let described = line.is_some_and(|line| line.split_whitespace().count() > 1);
    assert!(described, "version is listed with a description: {help}");
    let output = run(&["help", "version"]);
    assert!(output.status.success());
    let usage = stdout_of(&output);
    assert!(usage.contains("Usage: ctxm version"), "{usage}");
}

#[test]
fn the_version_command_refuses_arguments() {
    let output = Sandbox::with_empty_home().run(&["version", "extra"]);
    assert_eq!(exit_code(&output), 1);
    assert_eq!(stdout_of(&output), "");
}
