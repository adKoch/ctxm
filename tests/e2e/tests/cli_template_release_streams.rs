//! `ctxm template release` and what the process is given (`.claude/rules/cli.md` 3, 6, 8, 9 and
//! 14; `.claude/rules/network-security.md` 11 and 14): the arguments' bytes, stdin and its
//! timing, and a stdout or stderr that is a pipe. Whatever it is given, a release is stored only
//! after a yes to a review that was shown and still holds; the library folder is compared byte
//! for byte, `.git` included. The refusals of the plan and the store:
//! `cli_template_release_refusals.rs`.

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::{Child, ChildStderr, Command, Output, Stdio};

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{binary, exit_code, stderr_of};
use ctxm_e2e::release_tags::{release, ReleaseTag};
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};

/// `coding` released at 2.0, then changed and committed: a release would be stored.
fn coding_changed_since_2_0() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let at_2_0 = TemplateRelease {
        template: "coding",
        version: "2.0",
        released_at: 100,
    };
    release_template(&sandbox.library, &at_2_0);
    commit_template(&sandbox.library, "coding", "work after 2.0");
    sandbox
}

/// `ctxm template release coding <version>`, the version as the OS passes it (not UTF-8 too),
/// with only `CTXM_LIBRARY` set and stdin piped; the caller chooses stdout. `ApplySandbox` takes
/// UTF-8 arguments and pipes stdout, so it can give neither case.
fn release_command(sandbox: &ApplySandbox, version: &OsStr) -> Command {
    let mut command = Command::new(binary());
    command
        .args(["template", "release", "coding"])
        .arg(version)
        .env_clear()
        .env("CTXM_LIBRARY", sandbox.library.path())
        .current_dir(sandbox.home())
        .stdin(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Runs the command with `y` on stdin: what would store the release, were it allowed.
fn answered_yes(mut command: Command) -> Output {
    let mut child = command.spawn().expect("ctxm starts");
    let mut stdin = child.stdin.take().expect("stdin");
    // ctxm may end before it reads the answer: a closed pipe here is fine.
    let _ = stdin.write_all(b"y\n");
    drop(stdin);
    child.wait_with_output().expect("ctxm ends")
}

// catches: a version that is not UTF-8 taken lossily (`3.0\u{fffd}`) instead of refused.
#[test]
fn a_version_that_is_not_utf8_is_refused() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());
    let mut command = release_command(&sandbox, OsStr::from_bytes(b"3.0\xff"));
    command.stdout(Stdio::piped());

    let output = answered_yes(command);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("error: invalid UTF-8"));
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

// catches: an empty stdin, or an answer other than yes, taken as a yes (`.claude/rules/cli.md` 9).
#[test]
fn an_empty_stdin_or_another_answer_aborts_with_exit_three() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());
    for answers in ["", "\n", "n\n", "yy\n", "j\n"] {
        let output = sandbox.answering(answers, &["template", "release", "coding", "3.0"]);

        assert_eq!(exit_code(&output), 3, "{answers:?}: {}", stderr_of(&output));
        assert!(stderr_of(&output).contains("Aborted: nothing was written."));
        assert_eq!(snapshot_of(sandbox.library.path()), before, "{answers:?}");
    }
}

// catches: a closed pipe taken as shown, so the question is asked and a `y` releases what the
// owner never saw (`.claude/rules/cli.md` 6 and 14).
#[test]
fn a_closed_pipe_ends_quietly_with_nothing_released() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let mut command = release_command(&sandbox, OsStr::new("3.0"));
    command.stdout(writer);

    let output = answered_yes(command);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    assert!(!stderr.contains("error:"), "{stderr}");
    assert!(!stderr.contains("Release coding@3.0?"), "{stderr}");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

// catches: a release with stdout not open (`>&-`, not a pipe) asking all the same and tagging on
// `y` a review that went nowhere (`.claude/rules/cli.md` 7; `v0.8-closed-stdout`).
#[test]
fn a_stdout_that_is_not_open_is_refused_with_nothing_released() {
    let sandbox = coding_changed_since_2_0();
    let before = snapshot_of(sandbox.library.path());

    let arguments = ["template", "release", "coding", "3.0"];
    let output = sandbox.answering_with_stdout_not_open("y\n", &arguments);

    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{stderr}");
    assert!(stderr.starts_with("error: stdout is not open"), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

// catches: colour codes in a refusal when stderr is a pipe (`.claude/rules/cli.md` 3). `NO_COLOR`
// on a terminal needs a terminal: the milestone's probe.
#[test]
fn a_refusal_through_a_pipe_carries_no_colour_codes() {
    let sandbox = coding_changed_since_2_0();
    let mut command = release_command(&sandbox, OsStr::new("2.0"));
    command.stdout(Stdio::piped());

    let output = answered_yes(command);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains("error: `coding@2.0` is already released"));
    assert!(!stderr_of(&output).contains('\u{1b}'));
}

// catches: a release stored over a review that did not show the version tagged while the
// question waited: the plan is not made again after the `y`, or its identifier not compared
// (`.claude/rules/cli.md` 8, `.claude/rules/network-security.md` 11).
#[test]
fn a_version_tagged_while_the_question_waits_is_refused_after_the_yes() {
    let sandbox = coding_changed_since_2_0();
    let mut command = release_command(&sandbox, OsStr::new("3.0"));
    let mut child = command.stdout(Stdio::piped()).spawn().expect("ctxm starts");
    let mut stderr = child.stderr.take().expect("stderr");
    read_until(&mut stderr, "Release coding@3.0?");
    tag_2_5_by_hand(&sandbox);
    let before = snapshot_of(sandbox.library.path());

    let rest = answer_yes(&mut child, stderr);

    let output = child.wait_with_output().expect("ctxm ends");
    assert_eq!(exit_code(&output), 1, "{rest}");
    let errors: Vec<&str> = rest
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    let reason = "the library changed while the question was asked";
    assert!(errors.len() == 1 && errors[0].contains(reason), "{rest}");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

/// Releases `coding@2.5` by hand on 2.0's commit: the latest version changes, the content
/// does not, so only the identifier tells the plan changed.
fn tag_2_5_by_hand(sandbox: &ApplySandbox) {
    let at_2_0 = commit_of(sandbox, "coding@2.0");
    release(
        &sandbox.library,
        &ReleaseTag::on(&at_2_0, "coding", "2.5").at(200),
    );
}

/// Reads `stderr` until `text` appears; panics when it ends first.
fn read_until(stderr: &mut ChildStderr, text: &str) {
    let mut printed = Vec::new();
    let mut byte = [0u8; 1];
    while !String::from_utf8_lossy(&printed).contains(text) {
        let read = stderr.read(&mut byte).expect("stderr");
        let so_far = String::from_utf8_lossy(&printed);
        assert_eq!(read, 1, "ended before {text:?}: {so_far}");
        printed.push(byte[0]);
    }
}

/// Answers `y` to the question that waits, then returns what ctxm printed on stderr after it.
fn answer_yes(child: &mut Child, mut stderr: ChildStderr) -> String {
    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(b"y\n").expect("the answer is read");
    drop(stdin);
    let mut rest = String::new();
    stderr.read_to_string(&mut rest).expect("stderr");
    rest
}

fn commit_of(sandbox: &ApplySandbox, release: &str) -> String {
    let repository = sandbox.library.repository();
    let object = repository.revparse_single(release).expect("the release");
    object.peel_to_commit().expect("a commit").id().to_string()
}
