//! The sandbox of the `cli_apply*.rs` tests: a temporary home (`cli_sandbox`), a temporary
//! library and a project folder, and runs of `ctxm -C <project>` with the user's answers on stdin.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::cli_sandbox::{binary, stdout_of, Sandbox};
use crate::library_repo::{manifest_path, LibraryRepo};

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
        self.library.write(&manifest_path(name), toml.as_bytes());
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
        self.answering_in(&self.project, answers, arguments)
    }

    /// Runs `ctxm -C <folder> <arguments>` with `answers` as stdin: another project of the
    /// same home and library.
    pub fn answering_in(&self, folder: &Path, answers: &str, arguments: &[&str]) -> Output {
        let mut command = self.command(folder, arguments);
        command.env("HOME", self.sandbox.home());
        answered(command, answers)
    }

    /// Runs `ctxm -C <project> <arguments>` with an empty stdin.
    pub fn run(&self, arguments: &[&str]) -> Output {
        self.answering("", arguments)
    }

    /// Runs `ctxm -C <project> <arguments>` with `answers` as stdin and no `HOME`: only
    /// `CTXM_LIBRARY` and `XDG_CONFIG_HOME` (`<home>/config`) are set.
    pub fn answering_without_home(&self, answers: &str, arguments: &[&str]) -> Output {
        let mut command = self.command(&self.project, arguments);
        command.env("XDG_CONFIG_HOME", self.sandbox.home().join("config"));
        answered(command, answers)
    }

    /// Runs `ctxm -C <project> <arguments>` with an empty stdin and no library configured: only
    /// `HOME` is set, and the default library under it does not exist.
    pub fn run_without_library(&self, arguments: &[&str]) -> Output {
        let mut command = self.command(&self.project, arguments);
        command
            .env_remove("CTXM_LIBRARY")
            .env("HOME", self.sandbox.home());
        answered(command, "")
    }

    /// Runs `ctxm -C <project> <arguments>` with `answers` as stdin and descriptor 1 not open
    /// (a shell closes it with `>&-`), not a pipe.
    pub fn answering_with_stdout_not_open(&self, answers: &str, arguments: &[&str]) -> Output {
        self.answering_redirected(">&-", answers, arguments)
    }

    /// Runs `ctxm -C <project> <arguments>` with `answers` as stdin and stdout sent to
    /// `/dev/null` as a shell's `>/dev/null` does.
    pub fn answering_with_stdout_discarded(&self, answers: &str, arguments: &[&str]) -> Output {
        self.answering_redirected(">/dev/null", answers, arguments)
    }

    /// A shell applies `redirection` to stdout, then becomes ctxm.
    fn answering_redirected(&self, redirection: &str, answers: &str, arguments: &[&str]) -> Output {
        let mut shell = Command::new("sh");
        let script = format!("exec \"$0\" \"$@\" {redirection}");
        shell.arg("-c").arg(script).arg(binary());
        let mut command = self.prepared(shell, &self.project, arguments);
        command.env("HOME", self.sandbox.home());
        answered(command, answers)
    }

    /// `ctxm <arguments>` run from the home (no `-C`), arguments as the OS passes them (not
    /// UTF-8 too), only `CTXM_LIBRARY` set, stdin and stderr piped. The caller chooses stdout and
    /// runs it with `answered`.
    pub fn command_with_os_arguments(&self, arguments: &[&OsStr]) -> Command {
        let mut command = Command::new(binary());
        command
            .args(arguments)
            .env_clear()
            .env("CTXM_LIBRARY", self.library.path())
            .current_dir(self.sandbox.home())
            .stdin(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    pub fn home(&self) -> &Path {
        self.sandbox.home()
    }

    /// The folder of the home's registry and default library.
    pub fn data_folder(&self) -> PathBuf {
        self.sandbox.data_folder()
    }

    pub fn registry_file(&self) -> PathBuf {
        self.sandbox.registry_file()
    }

    fn command(&self, folder: &Path, arguments: &[&str]) -> Command {
        self.prepared(Command::new(binary()), folder, arguments)
    }

    /// `command` given `-C <folder> <arguments>`, only `CTXM_LIBRARY` set, its streams piped.
    fn prepared(&self, mut command: Command, folder: &Path, arguments: &[&str]) -> Command {
        command
            .arg("-C")
            .arg(folder)
            .args(arguments)
            .env_clear()
            .env("CTXM_LIBRARY", self.library.path())
            .current_dir(self.sandbox.home())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Every file of the project with its bytes, `.ctxm/` included.
    pub fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        snapshot_of(&self.project)
    }
}

/// Runs `command` with `answers` written to its stdin.
pub fn answered(mut command: Command, answers: &str) -> Output {
    let mut child = command.spawn().expect("ctxm starts");
    let mut stdin = child.stdin.take().expect("stdin");
    // ctxm may exit before reading everything (an error first): a closed pipe is fine.
    let _ = stdin.write_all(answers.as_bytes());
    drop(stdin);
    child.wait_with_output().expect("ctxm runs")
}

/// Every file under `folder` with its bytes.
pub fn snapshot_of(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(folder, &mut files);
    files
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
