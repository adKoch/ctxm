//! The `ctxm` binary: `--version` and `--help` (TSK-001).

use std::process::{Command, Output};

use ctxm_e2e::cli_sandbox::{binary, stdout_of};

fn run(argument: &str) -> Output {
    Command::new(binary())
        .arg(argument)
        .output()
        .expect("ctxm runs")
}

#[test]
fn version_prints_the_workspace_version() {
    let output = run("--version");
    assert!(output.status.success());
    assert_eq!(stdout_of(&output).trim(), "ctxm 0.4.0");
}

#[test]
fn help_describes_the_command_and_exits_ok() {
    let output = run("--help");
    assert!(output.status.success());
    let help = stdout_of(&output);
    assert!(help.contains("Usage: ctxm"), "{help}");
    assert!(help.contains("--version"), "{help}");
}
