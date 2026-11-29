//! The sandbox of the `cli*.rs` tests: runs the real `ctxm` binary with HOME and the XDG
//! directories inside a temporary folder, never the owner's.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use tempfile::TempDir;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Builds `ctxm` once and returns its path; the binary belongs to another package.
pub fn binary() -> &'static PathBuf {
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

/// A throwaway home directory for one test.
pub struct Sandbox {
    home: TempDir,
}

impl Sandbox {
    pub fn with_empty_home() -> Self {
        Self {
            home: tempfile::tempdir().expect("temp home"),
        }
    }

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    /// Where ctxm keeps its data: the default library and the registry.
    pub fn data_folder(&self) -> PathBuf {
        self.home().join(".local/share/ctxm")
    }

    pub fn default_library(&self) -> PathBuf {
        self.data_folder().join("library")
    }

    /// The home's registry, where ctxm lists each project under its templates.
    pub fn registry_file(&self) -> PathBuf {
        self.data_folder().join("registry.toml")
    }

    pub fn config_file(&self) -> PathBuf {
        self.home().join(".config/ctxm/config.toml")
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        self.run_with(arguments, &[])
    }

    /// Runs with only HOME and the given variables set.
    pub fn run_with(&self, arguments: &[&str], variables: &[(&str, &Path)]) -> Output {
        self.prepared(Command::new(binary()), arguments, variables)
            .output()
            .expect("ctxm runs")
    }

    /// `command` given `arguments`, run from the home with only HOME and `variables` set.
    pub fn prepared(
        &self,
        mut command: Command,
        arguments: &[&str],
        variables: &[(&str, &Path)],
    ) -> Command {
        command
            .args(arguments)
            .env_clear()
            .env("HOME", self.home())
            .envs(variables.iter().copied())
            .current_dir(self.home());
        command
    }
}

pub fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn exit_code(output: &Output) -> i32 {
    output.status.code().expect("exited normally")
}
