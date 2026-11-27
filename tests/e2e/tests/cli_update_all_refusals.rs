//! `ctxm update --all` refusals (TSK-016): each says why, exits 1 and writes nothing.

use std::fs;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::update_all_sandbox::Machine;
use ctxm_e2e::update_sandbox::{next_claude_md, FIRST_RULES};

/// Runs `ctxm <arguments>` and checks it refused with `reason`, the project and the registry
/// untouched.
fn assert_refused(machine: &Machine, arguments: &[&str], reason: &str) {
    let project = machine.snapshot("api");
    let registry = machine.registry();

    let output = machine.in_project("api", "y\n", arguments);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    assert!(stderr.contains(reason), "{reason} in:\n{stderr}");
    assert!(stderr.contains("nothing was written"), "{stderr}");
    assert_eq!(machine.snapshot("api"), project);
    assert_eq!(machine.registry(), registry);
}

fn changed_library() -> Machine {
    let machine = Machine::with_projects(&["api"]);
    next_claude_md(&machine.sandbox, FIRST_RULES, "Plain words.");
    machine
}

#[test]
fn an_unknown_template_is_named() {
    let machine = changed_library();
    let arguments = ["update", "--all", "go"];
    assert_refused(&machine, &arguments, "the library has no template go");
}

#[test]
fn all_with_yes_is_refused() {
    let machine = changed_library();
    let arguments = ["update", "--all", "rust", "--yes", "0123"];
    assert_refused(&machine, &arguments, "`--all` cannot be used with `--yes`");
}

#[test]
fn a_registry_that_cannot_be_read_is_named() {
    let machine = changed_library();
    fs::write(machine.sandbox.registry_file(), "version = 7\n").expect("written");
    let arguments = ["update", "--all", "rust"];
    assert_refused(&machine, &arguments, "format version 7");
}

#[test]
fn an_apply_with_a_registry_that_cannot_be_read_writes_nothing() {
    let machine = changed_library();
    fs::write(machine.sandbox.registry_file(), "not toml").expect("written");
    fs::create_dir_all(machine.project("web")).expect("folder");

    let output = machine.in_project("web", "y\n", &["apply", "rust"]);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert!(
        stderr_of(&output).contains("the registry"),
        "{}",
        stderr_of(&output)
    );
    assert!(machine.snapshot("web").is_empty());
}
