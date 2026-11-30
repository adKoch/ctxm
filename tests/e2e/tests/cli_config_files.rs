//! `ctxm config library` through the binary where the config file is read-only, behind links or
//! hard-linked: the exit code, the one `error:` line and what stays as it was (cli rule 14).

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};

const OLD_CONFIG: &str = "library = \"/srv/old\"\n";

/// A home whose config file names `/srv/old`.
fn configured_home() -> Sandbox {
    let sandbox = Sandbox::with_empty_home();
    let first = sandbox.run(&["config", "library", "/srv/old"]);
    assert_eq!(exit_code(&first), 0, "{}", stderr_of(&first));
    assert_eq!(
        fs::read_to_string(sandbox.config_file()).unwrap(),
        OLD_CONFIG
    );
    sandbox
}

/// Exit 1, nothing on stdout, and on stderr only `error: cannot <verb> "<config file>": <why>`.
fn assert_refused(sandbox: &Sandbox, verb: &str, why: &str) {
    let output = sandbox.run(&["config", "library", "/srv/new"]);
    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{stderr}");
    let config = sandbox.config_file();
    let expected = format!(
        "error: cannot {verb} \"{}\": {why}\n",
        config.to_string_lossy()
    );
    assert_eq!(stderr, expected);
    assert_eq!(stdout_of(&output), "");
}

fn names_beside(file: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(file.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn make_read_only(file: &Path) {
    fs::set_permissions(file, fs::Permissions::from_mode(0o444)).unwrap();
}

/// Whether this user may open `file` for writing, as root may a file of mode 0444.
fn may_write(file: &Path) -> bool {
    fs::OpenOptions::new().write(true).open(file).is_ok()
}

// catches: a read-only config replaced by the rename, or refused on more than one line or with
// another exit code, where 0.7's write refused it. Under root nothing is refused, so the test
// returns early and checks nothing; its note shows only with `-- --nocapture`.
#[test]
fn a_read_only_config_is_refused_on_one_line_and_kept() {
    let sandbox = configured_home();
    make_read_only(&sandbox.config_file());
    if may_write(&sandbox.config_file()) {
        eprintln!("skipped: this user may write a read-only file (root), so none is refused");
        return;
    }
    assert_refused(&sandbox, "write", "Permission denied (os error 13)");
    assert_eq!(
        fs::read_to_string(sandbox.config_file()).unwrap(),
        OLD_CONFIG
    );
    assert_eq!(names_beside(&sandbox.config_file()), ["config.toml"]);
}

// catches: a dangling link into a missing folder replaced by a file, refused on more than one
// line or with another error, or a staged file left behind.
#[test]
fn a_dangling_link_into_a_missing_folder_is_refused_on_one_line_and_kept() {
    let sandbox = Sandbox::with_empty_home();
    let link = sandbox.config_file();
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("missing/kept.toml", &link).unwrap();
    assert_refused(&sandbox, "write", "No such file or directory (os error 2)");
    assert_eq!(
        fs::read_link(&link).unwrap(),
        Path::new("missing/kept.toml")
    );
    assert_eq!(names_beside(&link), ["config.toml"]);
}

// catches: a loop of links followed for ever, replaced by a file, or refused on more than one line
// or with another error.
#[test]
fn a_loop_of_links_is_refused_on_one_line_and_kept() {
    let sandbox = Sandbox::with_empty_home();
    let link = sandbox.config_file();
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink("other.toml", &link).unwrap();
    symlink("config.toml", link.with_file_name("other.toml")).unwrap();
    let why = "Too many levels of symbolic links (os error 40)";
    assert_refused(&sandbox, "read", why);
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("other.toml"));
    assert_eq!(names_beside(&link), ["config.toml", "other.toml"]);
}

// catches: a write in place that changes every name of a hard-linked config, or a staged file
// left beside it.
#[test]
fn a_hard_linked_config_is_replaced_under_its_own_name_only() {
    let sandbox = configured_home();
    let file = sandbox.config_file();
    let other = file.with_file_name("other.toml");
    fs::hard_link(&file, &other).unwrap();
    let output = sandbox.run(&["config", "library", "/srv/new"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(stderr_of(&output), "");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "library = \"/srv/new\"\n"
    );
    assert_eq!(fs::read_to_string(&other).unwrap(), OLD_CONFIG);
    assert_eq!(names_beside(&file), ["config.toml", "other.toml"]);
}
