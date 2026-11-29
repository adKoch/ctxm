//! `ctxm config library` refuses a staged path it did not create (`.claude/rules/network-security.md`
//! 13): a planted file, link or folder is kept, and so are its target and the config file.

use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use ctxm_e2e::cli_sandbox::{binary, exit_code, stderr_of, Sandbox};

const OLD_CONFIG: &str = "library = \"/srv/old\"\n";

/// A home whose config file names `/srv/old`.
fn configured_home() -> Sandbox {
    let sandbox = Sandbox::with_empty_home();
    let config = sandbox.run(&["config", "library", "/srv/old"]);
    assert_eq!(exit_code(&config), 0, "{}", stderr_of(&config));
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
    sandbox
}

/// Runs `ctxm config library /srv/new` after `plant` put something at the staged path of that
/// very run: a shell waits for a line and then becomes `ctxm`, so the process id is known first.
fn run_with_planted(sandbox: &Sandbox, plant: impl FnOnce(&Path)) -> (Output, PathBuf) {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "read -r go; exec \"$0\" \"$@\""])
        .arg(binary())
        .args(["config", "library", "/srv/new"])
        .env_clear()
        .env("HOME", sandbox.home())
        .current_dir(sandbox.home())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh runs");
    let staged = staged_path(&sandbox.config_file(), child.id());
    plant(&staged);
    let mut go = child.stdin.take().expect("stdin");
    go.write_all(b"go\n").expect("the shell reads");
    drop(go);
    (child.wait_with_output().expect("ctxm runs"), staged)
}

fn staged_path(config: &Path, process: u32) -> PathBuf {
    let mut name = config.as_os_str().to_owned();
    name.push(format!(".{process}.new"));
    PathBuf::from(name)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("readable")
}

fn assert_refused(output: &Output, config: &Path, staged: &Path) {
    let stderr = stderr_of(output);
    assert_eq!(exit_code(output), 1, "{stderr}");
    let expected = format!(
        "error: cannot write \"{}\": the staged file \"{}\" is already there; remove it and try \
         again\n",
        config.display(),
        staged.display()
    );
    assert_eq!(stderr, expected);
}

// catches: `config library` deleting a planted file at its staged path.
#[test]
fn a_planted_file_at_the_staged_path_is_refused_and_kept() {
    let sandbox = configured_home();
    let (output, staged) = run_with_planted(&sandbox, |staged| {
        std::fs::write(staged, "planted\n").unwrap();
    });
    assert_refused(&output, &sandbox.config_file(), &staged);
    assert_eq!(read(&staged), "planted\n");
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
}

// catches: `config library` deleting a planted link at its staged path, or writing its target.
#[test]
fn a_planted_link_at_the_staged_path_is_refused_and_kept_with_its_target() {
    let sandbox = configured_home();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim");
    std::fs::write(&target, "victim\n").unwrap();
    let (output, staged) = run_with_planted(&sandbox, |staged| symlink(&target, staged).unwrap());
    assert_refused(&output, &sandbox.config_file(), &staged);
    assert_eq!(std::fs::read_link(&staged).unwrap(), target);
    assert_eq!(read(&target), "victim\n");
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
}

// catches: `config library` removing or writing into a planted folder at its staged path.
#[test]
fn a_planted_folder_at_the_staged_path_is_refused_and_kept() {
    let sandbox = configured_home();
    let (output, staged) = run_with_planted(&sandbox, |staged| {
        std::fs::create_dir(staged).unwrap();
        std::fs::write(staged.join("inside"), "planted\n").unwrap();
    });
    assert_refused(&output, &sandbox.config_file(), &staged);
    assert_eq!(read(&staged.join("inside")), "planted\n");
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
}
