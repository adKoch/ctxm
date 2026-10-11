//! The `ctxm` binary: `--version` and `--help` (TSK-001).

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::OnceLock;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Builds `ctxm` once and returns its path; the binary belongs to another package.
fn binary() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let built = Command::new(cargo)
            .args(["build", "--quiet", "-p", "ctxm-cli"])
            .current_dir(workspace_root())
            .status()
            .expect("cargo runs");
        assert!(built.success(), "ctxm-cli builds");
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map_or_else(|| workspace_root().join("target"), PathBuf::from);
        target.join("debug/ctxm")
    })
}

fn run(argument: &str) -> Output {
    Command::new(binary())
        .arg(argument)
        .output()
        .expect("ctxm runs")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn version_prints_the_workspace_version() {
    let output = run("--version");
    assert!(output.status.success());
    assert_eq!(stdout_of(&output).trim(), "ctxm 0.1.0");
}

#[test]
fn help_describes_the_command_and_exits_ok() {
    let output = run("--help");
    assert!(output.status.success());
    let help = stdout_of(&output);
    assert!(help.contains("Usage: ctxm"), "{help}");
    assert!(help.contains("--version"), "{help}");
}
