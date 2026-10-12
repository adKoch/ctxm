//! `ctxm update --all <template>` (TSK-016): an apply registers its project, and the update
//! reaches every registered project with `ctxm update`'s review and question.

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::update_all_sandbox::Machine;
use ctxm_e2e::update_sandbox::{next_claude_md, FIRST_RULES};

const NEW_STYLE: &str = "Short lines, plain words.";

#[test]
fn an_apply_registers_the_project_once_and_changes_nothing_in_the_library() {
    let machine = Machine::with_projects(&["api", "cli"]);
    let commits = machine.sandbox.library.commit_count();
    std::fs::remove_dir_all(machine.project("cli").join(".ctxm")).expect("history removed");
    machine.apply_to("cli");

    let [api, cli] = ["api", "cli"].map(|name| machine.project(name).display().to_string());
    assert_eq!(
        machine.registry(),
        format!("version = 1\n\n[templates]\nrust = [\"{api}\", \"{cli}\"]\n")
    );
    assert!(machine.sandbox.library.status_lines().is_empty());
    assert_eq!(machine.sandbox.library.commit_count(), commits);
}

#[test]
fn every_project_gets_the_update_after_its_own_review_and_question() {
    let machine = Machine::with_projects(&["api", "cli"]);
    next_claude_md(&machine.sandbox, FIRST_RULES, NEW_STYLE);

    let output = machine.update_all("y\ny\n", &[]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    for name in ["api", "cli"] {
        assert!(
            machine.read(name, "CLAUDE.md").contains(NEW_STYLE),
            "{name}"
        );
    }
    let stdout = stdout_of(&output);
    assert_eq!(
        stdout.matches("update template rust (commit ").count(),
        2,
        "{stdout}"
    );
    assert_eq!(
        stderr_of(&output)
            .matches("Apply? [y/N/d=show diff]")
            .count(),
        2
    );
    let api = machine.project("api").display().to_string();
    assert!(
        stdout.contains(&format!("  updated      {api}\n")),
        "{stdout}"
    );
}

#[test]
fn a_declined_project_is_left_alone_and_the_next_one_is_still_asked() {
    let machine = Machine::with_projects(&["api", "cli"]);
    next_claude_md(&machine.sandbox, FIRST_RULES, NEW_STYLE);
    let api_before = machine.snapshot("api");

    let output = machine.update_all("n\ny\n", &[]);

    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    assert_eq!(machine.snapshot("api"), api_before);
    assert!(machine.read("cli", "CLAUDE.md").contains(NEW_STYLE));
    assert!(stdout_of(&output).contains("  declined     "));
}

#[test]
fn a_dry_run_shows_every_review_and_writes_nothing() {
    let machine = Machine::with_projects(&["api", "cli"]);
    next_claude_md(&machine.sandbox, FIRST_RULES, NEW_STYLE);
    let before = [machine.snapshot("api"), machine.snapshot("cli")];

    let output = machine.update_all("", &["--dry-run"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!([machine.snapshot("api"), machine.snapshot("cli")], before);
    let stdout = stdout_of(&output);
    assert_eq!(stdout.matches("\nplan ").count(), 2, "{stdout}");
    assert_eq!(stdout.matches("  reviewed     ").count(), 2, "{stdout}");
    assert!(!stdout.contains("--yes"), "{stdout}");
    assert!(!stderr_of(&output).contains("Apply?"));
}

#[test]
fn porcelain_groups_each_projects_records_and_ends_with_the_outcomes() {
    let machine = Machine::with_projects(&["api", "cli"]);
    next_claude_md(&machine.sandbox, FIRST_RULES, NEW_STYLE);

    let output = machine.update_all("", &["--dry-run", "--porcelain"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let kinds: Vec<&str> = stdout
        .lines()
        .filter_map(|line| line.split('\t').next())
        .filter(|kind| ["project", "plan", "outcome"].contains(kind))
        .collect();
    assert_eq!(
        kinds,
        ["project", "plan", "project", "plan", "outcome", "outcome"]
    );
    let cli = machine.project("cli").display().to_string();
    assert!(
        stdout.ends_with(&format!("outcome\t{cli}\treviewed\n")),
        "{stdout}"
    );
}
