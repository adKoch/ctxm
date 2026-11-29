//! `ctxm` finds and creates the library: location order, `library init`, `config library` (TSK-027).

use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::library_repo::{FRAGMENTS_FOLDER, TEMPLATES_FOLDER};
use git2::Repository;

fn commit_count(path: &std::path::Path) -> usize {
    let repository = Repository::open(path).expect("a repository");
    let mut walk = repository.revwalk().expect("walk");
    walk.push_head().expect("head");
    walk.count()
}

#[test]
fn the_library_is_found_by_environment_then_config_then_default() {
    let sandbox = Sandbox::with_empty_home();
    let (configured, _) = claude_workflow_library();
    let (from_environment, _) = claude_workflow_library();
    init_default_library(&sandbox);

    let by_default = sandbox.run(&["templates"]);
    assert!(
        stderr_of(&by_default).contains("(default)"),
        "{by_default:?}"
    );

    let config = sandbox.run(&["config", "library", configured.path().to_str().unwrap()]);
    assert_eq!(exit_code(&config), 0, "{}", stderr_of(&config));
    let by_config = sandbox.run(&["templates"]);
    assert!(stderr_of(&by_config).contains("(config)"));

    let variables = [("CTXM_LIBRARY", from_environment.path())];
    let by_environment = sandbox.run_with(&["templates"], &variables);
    let note = stderr_of(&by_environment);
    assert!(note.contains("(environment)"), "{note}");
    assert!(
        note.contains(from_environment.path().to_str().unwrap()),
        "{note}"
    );
}

fn init_default_library(sandbox: &Sandbox) {
    let output = sandbox.run(&["library", "init"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
}

#[test]
fn init_creates_a_repository_with_the_layout_and_one_commit() {
    let sandbox = Sandbox::with_empty_home();
    let output = sandbox.run(&["library", "init"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let library = sandbox.default_library();
    assert!(library.join(TEMPLATES_FOLDER).is_dir());
    assert!(library.join(FRAGMENTS_FOLDER).is_dir());
    assert_eq!(commit_count(&library), 1);
    assert!(stdout_of(&sandbox.run(&["templates"])).is_empty());
}

#[test]
fn a_second_init_refuses_and_changes_nothing() {
    let sandbox = Sandbox::with_empty_home();
    init_default_library(&sandbox);
    let head = Repository::open(sandbox.default_library())
        .unwrap()
        .head()
        .unwrap()
        .target();
    let again = sandbox.run(&["library", "init"]);
    assert_eq!(exit_code(&again), 1);
    assert!(stderr_of(&again).contains("nothing was changed"));
    let after = Repository::open(sandbox.default_library())
        .unwrap()
        .head()
        .unwrap()
        .target();
    assert_eq!(head, after);
}

#[test]
fn xdg_directories_are_honoured() {
    let sandbox = Sandbox::with_empty_home();
    let data = sandbox.home().join("data");
    let config = sandbox.home().join("conf");
    let variables = [
        ("XDG_DATA_HOME", data.as_path()),
        ("XDG_CONFIG_HOME", config.as_path()),
    ];
    let output = sandbox.run_with(&["library", "init"], &variables);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(commit_count(&data.join("ctxm/library")), 1);
}

#[test]
fn templates_without_a_library_point_to_init() {
    let sandbox = Sandbox::with_empty_home();
    let output = sandbox.run(&["templates"]);
    assert_eq!(exit_code(&output), 1);
    assert!(stderr_of(&output).contains("ctxm library init"));
}

#[test]
fn config_library_without_a_path_prints_the_configured_one() {
    let sandbox = Sandbox::with_empty_home();
    assert!(stdout_of(&sandbox.run(&["config", "library"])).is_empty());
    sandbox.run(&["config", "library", "/srv/lib"]);
    assert_eq!(
        stdout_of(&sandbox.run(&["config", "library"])).trim(),
        "\"/srv/lib\""
    );
    assert!(sandbox.config_file().is_file());
}

#[test]
fn dash_c_changes_the_directory_for_relative_paths() {
    let sandbox = Sandbox::with_empty_home();
    let project = sandbox.home().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let output = sandbox.run(&["-C", project.to_str().unwrap(), "config", "library", "lib"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let shown = stdout_of(&sandbox.run(&["config", "library"]));
    assert!(shown.contains("project/lib"), "{shown}");
}
