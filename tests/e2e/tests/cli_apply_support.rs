//! Shared by the `cli_apply*.rs` tests (included with `#[path]`): a temporary home, a temporary
//! library and a project folder, and runs of `ctxm -C <project>` with the user's answers on stdin.
#![allow(dead_code)] // each including test file uses a part

#[path = "cli_support.rs"]
pub mod support;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use ctxm_e2e::library_repo::LibraryRepo;
use support::{binary, Sandbox};

pub use support::{exit_code, stderr_of, stdout_of};

pub struct ApplySandbox {
    sandbox: Sandbox,
    pub library: LibraryRepo,
    project: PathBuf,
}

impl ApplySandbox {
    /// An empty project and a library holding only what the test writes.
    pub fn empty() -> Self {
        let sandbox = Sandbox::with_empty_home();
        let project = sandbox.home().join("project");
        fs::create_dir_all(&project).expect("project folder");
        Self {
            sandbox,
            library: LibraryRepo::init(),
            project,
        }
    }

    pub fn project(&self) -> &Path {
        &self.project
    }

    /// Writes `local/templates/<name>/template.toml`.
    pub fn template(&self, name: &str, toml: &str) {
        let path = format!("local/templates/{name}/template.toml");
        self.library.write(&path, toml.as_bytes());
    }

    /// Writes `local/fragments/<path>`.
    pub fn fragment(&self, path: &str, bytes: &[u8]) {
        self.library
            .write(&format!("local/fragments/{path}"), bytes);
    }

    pub fn executable_fragment(&self, path: &str, bytes: &[u8]) {
        let path = format!("local/fragments/{path}");
        self.library.write_executable(&path, bytes);
    }

    /// Commits the library; returns the commit id.
    pub fn commit(&self) -> String {
        self.library.commit_all("library")
    }

    /// Writes a file of the project.
    pub fn project_file(&self, path: &str, bytes: &[u8]) {
        let path = self.project.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("folders");
        fs::write(path, bytes).expect("written");
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.project.join(path)).expect("readable")
    }

    /// Runs `ctxm -C <project> <arguments>` with `answers` as stdin.
    pub fn answering(&self, answers: &str, arguments: &[&str]) -> Output {
        let mut child = self.command(arguments).spawn().expect("ctxm starts");
        let mut stdin = child.stdin.take().expect("stdin");
        // ctxm may exit before reading everything (an error first): a closed pipe is fine.
        let _ = stdin.write_all(answers.as_bytes());
        drop(stdin);
        child.wait_with_output().expect("ctxm runs")
    }

    /// Runs `ctxm -C <project> <arguments>` with an empty stdin.
    pub fn run(&self, arguments: &[&str]) -> Output {
        self.answering("", arguments)
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(binary());
        command
            .arg("-C")
            .arg(&self.project)
            .args(arguments)
            .env_clear()
            .env("HOME", self.sandbox.home())
            .env("CTXM_LIBRARY", self.library.path())
            .current_dir(self.sandbox.home())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Every file of the project with its bytes, `.ctxm/` included.
    pub fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        collect(&self.project, &mut files);
        files
    }
}

fn collect(folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(folder).expect("readable folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.insert(path.clone(), fs::read(&path).expect("readable file"));
        }
    }
}

/// The identifier a review printed on its `plan <identifier>` line.
pub fn identifier_of(output: &Output) -> String {
    let stdout = stdout_of(output);
    let line = stdout.lines().find(|line| line.starts_with("plan "));
    let line = line.unwrap_or_else(|| panic!("a plan line in:\n{stdout}"));
    line["plan ".len()..].to_string()
}
