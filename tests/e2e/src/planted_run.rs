//! Runs of `ctxm` whose process id is known before it starts, so a test can plant something at
//! the path a run stages its write to (`<file>.<pid>.new`): a shell waits for one line, then
//! becomes `ctxm` in place (`exec`), keeping its process id.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::cli_sandbox::binary;

/// The shell, from the dev shell's PATH, given the binary; the caller adds ctxm's arguments and
/// environment. If the line never comes (the test died first), the shell ends without starting
/// ctxm.
pub fn shell_becoming_ctxm() -> Command {
    let mut shell = Command::new("sh");
    shell
        .arg("-c")
        .arg("read -r go && exec \"$0\" \"$@\"")
        .arg(binary());
    shell
}

/// Starts `command` (a `shell_becoming_ctxm`), calls `plant` with the process id ctxm will have,
/// then lets ctxm start with `answers` as the rest of its stdin.
pub fn run_after_planting(mut command: Command, plant: impl FnOnce(u32), answers: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh starts");
    plant(child.id());
    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(b"go\n").expect("the shell reads its line");
    // ctxm may exit before reading the answers (an error first): a closed pipe is fine.
    let _ = stdin.write_all(answers.as_bytes());
    drop(stdin);
    child.wait_with_output().expect("ctxm runs")
}

/// Where the run with process id `process` stages its replacement of `file`.
pub fn staged_path(file: &Path, process: u32) -> PathBuf {
    let mut name = OsString::from(file.as_os_str());
    name.push(format!(".{process}.new"));
    PathBuf::from(name)
}
