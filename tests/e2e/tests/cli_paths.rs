//! Library paths from the environment and the config file (TSK-027, review round 1).

#[path = "cli_support.rs"]
mod support;

use std::path::Path;

use support::{exit_code, stderr_of, stdout_of, Sandbox};

#[test]
fn a_relative_ctxm_library_is_resolved_before_dash_c() {
    let sandbox = Sandbox::with_empty_home();
    std::fs::create_dir_all(sandbox.home().join("sub")).unwrap();
    let variables = [("CTXM_LIBRARY", Path::new("rel"))];
    let created = sandbox.run_with(&["library", "init"], &variables);
    assert_eq!(exit_code(&created), 0, "{}", stderr_of(&created));
    let listed = sandbox.run_with(&["-C", "sub", "templates"], &variables);
    assert_eq!(exit_code(&listed), 0, "{}", stderr_of(&listed));
    let expected = sandbox.home().join("rel");
    assert!(stderr_of(&listed).contains(expected.to_str().unwrap()));
}

#[test]
fn a_relative_path_in_the_config_file_is_refused() {
    let sandbox = Sandbox::with_empty_home();
    std::fs::create_dir_all(sandbox.config_file().parent().unwrap()).unwrap();
    std::fs::write(sandbox.config_file(), "library = \"lib\"\n").unwrap();
    let output = sandbox.run(&["templates"]);
    assert_eq!(exit_code(&output), 1);
    assert!(
        stderr_of(&output).contains("absolute"),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn porcelain_config_library_is_a_library_record() {
    let sandbox = Sandbox::with_empty_home();
    sandbox.run(&["config", "library", "/srv/lib"]);
    let output = sandbox.run(&["--porcelain", "config", "library"]);
    assert_eq!(stdout_of(&output), "library\tconfig\t/srv/lib\n");
}

#[test]
fn init_on_a_folder_that_cannot_be_read_reports_the_real_cause() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::with_empty_home();
    let locked = sandbox.home().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let variables = [("CTXM_LIBRARY", locked.as_path())];
    let output = sandbox.run_with(&["library", "init"], &variables);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(exit_code(&output), 1);
    assert!(
        stderr_of(&output).contains("ermission denied"),
        "{}",
        stderr_of(&output)
    );
}
