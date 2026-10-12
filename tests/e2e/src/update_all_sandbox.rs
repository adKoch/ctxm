//! Several projects using one template, for `ctxm update --all` (TSK-016): template `rust`
//! (`update_sandbox`) applied through the binary to a folder per name under one temporary home,
//! so the registry (`~/.local/share/ctxm/registry.toml`) lists them all. A test then changes the
//! projects or the library (`update_sandbox::next_claude_md(&machine.sandbox, ..)`) and runs
//! `update_all`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use crate::apply_sandbox::{snapshot_of, ApplySandbox};
use crate::cli_sandbox::{exit_code, stderr_of};
use crate::update_sandbox::committed_rust;

pub struct Machine {
    pub sandbox: ApplySandbox,
}

impl Machine {
    /// `rust` applied to `<home>/<name>` for each name, in order, each answered `y`.
    pub fn with_projects(names: &[&str]) -> Self {
        let machine = Self {
            sandbox: committed_rust(),
        };
        names.iter().for_each(|name| machine.apply_to(name));
        machine
    }

    /// Applies `rust` to `<home>/<name>`, made if missing.
    pub fn apply_to(&self, name: &str) {
        fs::create_dir_all(self.home().join(name)).expect("project folder");
        let output = self.in_project(name, "y\n", &["apply", "rust"]);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    }

    /// The project's absolute path as ctxm records it (the home with symlinks resolved).
    pub fn project(&self, name: &str) -> PathBuf {
        let home = fs::canonicalize(self.home()).expect("the home exists");
        home.join(name)
    }

    pub fn registry_path(&self) -> PathBuf {
        self.home().join(".local/share/ctxm/registry.toml")
    }

    pub fn registry(&self) -> String {
        fs::read_to_string(self.registry_path()).expect("a registry")
    }

    /// Runs `ctxm update --all rust <arguments>` from the home, `answers` on stdin.
    pub fn update_all(&self, answers: &str, arguments: &[&str]) -> Output {
        let mut command = vec!["update", "--all", "rust"];
        command.extend_from_slice(arguments);
        self.sandbox.answering_in(self.home(), answers, &command)
    }

    /// Runs `ctxm -C <home>/<name> <arguments>`.
    pub fn in_project(&self, name: &str, answers: &str, arguments: &[&str]) -> Output {
        let folder = self.home().join(name);
        self.sandbox.answering_in(&folder, answers, arguments)
    }

    pub fn read(&self, name: &str, path: &str) -> String {
        let file = self.home().join(name).join(path);
        fs::read_to_string(file).expect("readable")
    }

    pub fn write(&self, name: &str, path: &str, text: &str) {
        fs::write(self.home().join(name).join(path), text).expect("written");
    }

    pub fn snapshot(&self, name: &str) -> BTreeMap<PathBuf, Vec<u8>> {
        snapshot_of(&self.home().join(name))
    }

    fn home(&self) -> &Path {
        self.sandbox.home()
    }
}
