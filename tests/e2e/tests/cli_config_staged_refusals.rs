//! `ctxm config library` refuses a staged path it did not create (`.claude/rules/network-security.md`
//! 13): a planted file, link or folder is kept, and so are its target and the config file.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Output;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, Sandbox};
use ctxm_e2e::planted_run::{run_after_planting, shell_becoming_ctxm, staged_path};

const OLD_CONFIG: &str = "library = \"/srv/old\"\n";

/// A home whose config file names `/srv/old`.
fn configured_home() -> Sandbox {
    let sandbox = Sandbox::with_empty_home();
    let config = sandbox.run(&["config", "library", "/srv/old"]);
    assert_eq!(exit_code(&config), 0, "{}", stderr_of(&config));
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
    sandbox
}

/// Runs `ctxm config library /srv/new` with `variables` after `plant` put something at the
/// staged path of `config` for that very run.
fn run_with_planted(
    sandbox: &Sandbox,
    variables: &[(&str, &Path)],
    config: &Path,
    plant: impl FnOnce(&Path),
) -> (Output, PathBuf) {
    let arguments = ["config", "library", "/srv/new"];
    let command = sandbox.prepared(shell_becoming_ctxm(), &arguments, variables);
    let mut staged = PathBuf::new();
    let output = run_after_planting(
        command,
        |process| {
            staged = staged_path(config, process);
            plant(&staged);
        },
        "",
    );
    (output, staged)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("readable")
}

/// Exit 1 and the one refusal line; `config` and `staged` as `shown` prints them.
fn assert_refused(output: &Output, config: &str, staged: &str) {
    let stderr = stderr_of(output);
    assert_eq!(exit_code(output), 1, "{stderr}");
    let expected = format!(
        "error: cannot write \"{config}\": something is already at its staged path \"{staged}\", \
         which was left as it was; the config file is unchanged. Run the command again\n"
    );
    assert_eq!(stderr, expected);
}

fn assert_refused_in(output: &Output, sandbox: &Sandbox, staged: &Path) {
    let config = sandbox.config_file();
    assert_refused(output, &config.to_string_lossy(), &staged.to_string_lossy());
}

// catches: `config library` deleting a planted file at its staged path.
#[test]
fn a_planted_file_at_the_staged_path_is_refused_and_kept() {
    let sandbox = configured_home();
    let (output, staged) = run_with_planted(&sandbox, &[], &sandbox.config_file(), |staged| {
        std::fs::write(staged, "planted\n").unwrap();
    });
    assert_refused_in(&output, &sandbox, &staged);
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
    let (output, staged) = run_with_planted(&sandbox, &[], &sandbox.config_file(), |staged| {
        symlink(&target, staged).unwrap();
    });
    assert_refused_in(&output, &sandbox, &staged);
    assert_eq!(std::fs::read_link(&staged).unwrap(), target);
    assert_eq!(read(&target), "victim\n");
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
}

// catches: `config library` removing or writing into a planted folder at its staged path.
#[test]
fn a_planted_folder_at_the_staged_path_is_refused_and_kept() {
    let sandbox = configured_home();
    let (output, staged) = run_with_planted(&sandbox, &[], &sandbox.config_file(), |staged| {
        std::fs::create_dir(staged).unwrap();
        std::fs::write(staged.join("inside"), "planted\n").unwrap();
    });
    assert_refused_in(&output, &sandbox, &staged);
    assert_eq!(read(&staged.join("inside")), "planted\n");
    assert_eq!(read(&sandbox.config_file()), OLD_CONFIG);
}

// catches: the refusal printing a newline or quote of the config's folder raw, breaking its line.
#[test]
fn a_taken_staged_path_in_an_odd_folder_is_refused_on_one_escaped_line() {
    let sandbox = Sandbox::with_empty_home();
    let odd = sandbox.home().join("odd\"\nname");
    let config = odd.join("ctxm/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, OLD_CONFIG).unwrap();
    let variables = [("XDG_CONFIG_HOME", odd.as_path())];
    let (output, staged) = run_with_planted(&sandbox, &variables, &config, |staged| {
        std::fs::write(staged, "planted\n").unwrap();
    });
    let shown_folder = format!("{}/odd\\\"\\nname", sandbox.home().display());
    let name = staged.file_name().unwrap().to_string_lossy();
    let shown_staged = format!("{shown_folder}/ctxm/{name}");
    assert_refused(
        &output,
        &format!("{shown_folder}/ctxm/config.toml"),
        &shown_staged,
    );
    assert_eq!(read(&staged), "planted\n");
    assert_eq!(read(&config), OLD_CONFIG);
}
