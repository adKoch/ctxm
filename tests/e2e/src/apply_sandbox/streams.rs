//! Runs of an `ApplySandbox` whose streams are not the usual pipes: stdout closed or discarded by
//! a shell, or chosen by the caller with arguments as the OS passes them.

use std::ffi::OsStr;
use std::process::{Command, Output, Stdio};

use super::{answered, ApplySandbox};
use crate::cli_sandbox::binary;

impl ApplySandbox {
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

    /// `command_with_os_arguments` of `arguments` and then `last`, an argument the OS may pass
    /// that is not UTF-8.
    pub fn command_ending_with_os_argument(&self, arguments: &[&str], last: &OsStr) -> Command {
        let mut all: Vec<&OsStr> = arguments.iter().map(OsStr::new).collect();
        all.push(last);
        self.command_with_os_arguments(&all)
    }
}
