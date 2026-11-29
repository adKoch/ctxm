//! `ctxm apply` whose registry's staged path is taken (`.claude/rules/network-security.md` 13):
//! the files are applied and reported, then one error line says the registry is unchanged; the
//! planted file and the registry are kept.

use std::fs;
use std::path::PathBuf;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::planted_run::staged_path;

/// Templates `one` and `two`; `one` is applied, so the registry lists the project.
fn one_applied() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template(
        "one",
        "[[entry]]\nfragment = \"one.md\"\ntarget = \"ONE.md\"\n",
    );
    sandbox.template(
        "two",
        "[[entry]]\nfragment = \"two.md\"\ntarget = \"TWO.md\"\n",
    );
    sandbox.fragment("one.md", b"# One\n");
    sandbox.fragment("two.md", b"# Two\n");
    sandbox.commit();
    let applied = sandbox.answering("y\n", &["apply", "one"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    sandbox
}

// catches: the registry's refusal of a taken staged path deleting the planted file, or not
// worded as the registry's own (the staged file read as what is unchanged).
#[test]
fn an_apply_whose_registry_staged_path_is_taken_reports_it_and_keeps_both() {
    let sandbox = one_applied();
    let registry = sandbox.registry_file();
    let before = fs::read_to_string(&registry).expect("the registry exists");
    let mut staged = PathBuf::new();
    let output = sandbox.answering_after_planting("y\n", &["apply", "two"], |process| {
        staged = staged_path(&registry, process);
        fs::write(&staged, "planted\n").unwrap();
    });

    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 1, "{stderr}");
    assert!(
        stdout_of(&output).contains("Applied template two"),
        "{stderr}"
    );
    assert_eq!(sandbox.read("TWO.md"), "# Two\n");
    let project = fs::canonicalize(sandbox.project()).unwrap();
    let expected = format!(
        "error: template two was applied to \"{}\", but the project could not be registered, so \
         `ctxm update --all` will not reach it: cannot write the registry \"{}\": something is \
         already at its staged path \"{}\", which was left as it was; the registry is unchanged",
        project.display(),
        registry.display(),
        staged.display()
    );
    let errors: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(errors, [expected.as_str()], "{stderr}");
    assert_eq!(fs::read_to_string(&staged).unwrap(), "planted\n");
    assert_eq!(fs::read_to_string(&registry).unwrap(), before);
}
