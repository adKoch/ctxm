//! `ctxm apply` and the registry of projects (TSK-016, TSK-043): a registry that cannot be saved
//! after the write still lets the apply report what it wrote; a registry that cannot be located
//! (no home directory) refuses the apply before anything is written.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// A library with template `rules`, and an empty project.
fn rules_library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    let template = "[[entry]]\nfragment = \"rules.md\"\ntarget = \"CLAUDE.md\"\n";
    sandbox.template("rules", template);
    sandbox.fragment("rules.md", b"## Rules\n");
    sandbox.commit();
    sandbox
}

/// Runs `ctxm <arguments>` answered `y` while the registry's folder is read-only: the registry
/// reads as empty, and saving it fails.
fn apply_with_a_read_only_registry(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let folder = sandbox.home().join(".local/share/ctxm");
    fs::create_dir_all(&folder).expect("registry folder");
    set_mode(&folder, 0o555);
    let output = sandbox.answering("y\n", arguments);
    set_mode(&folder, 0o755);
    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    assert!(stderr.contains("could not be registered"), "{stderr}");
    assert_eq!(sandbox.read("CLAUDE.md"), "## Rules\n");
    stdout_of(&output)
}

fn set_mode(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("permissions set");
}

#[test]
fn a_registry_that_cannot_be_saved_still_reports_what_was_written() {
    let sandbox = rules_library();
    let stdout = apply_with_a_read_only_registry(&sandbox, &["apply", "rules"]);
    assert!(
        stdout.contains("Applied template rules at commit"),
        "{stdout}"
    );
}

#[test]
fn a_registry_that_cannot_be_saved_still_prints_the_applied_record() {
    let sandbox = rules_library();
    let stdout = apply_with_a_read_only_registry(&sandbox, &["--porcelain", "apply", "rules"]);
    assert!(stdout.contains("\napplied\trules\tlocal\t"), "{stdout}");
}

#[test]
fn without_a_home_directory_apply_names_xdg_data_home_and_writes_nothing() {
    let sandbox = rules_library();
    let output = sandbox.answering_without_home("y\n", &["apply", "rules"]);
    assert_eq!(exit_code(&output), 1, "{}", stdout_of(&output));
    let stderr = stderr_of(&output);
    assert!(stderr.contains("set HOME or XDG_DATA_HOME"), "{stderr}");
    assert!(!stderr.contains("CTXM_LIBRARY"), "{stderr}");
    assert!(sandbox.snapshot().is_empty());
}

#[test]
fn without_a_home_directory_a_command_without_the_registry_still_runs() {
    let sandbox = rules_library();
    let output = sandbox.answering_without_home("", &["templates"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(stdout_of(&output).contains("rules"));
}
