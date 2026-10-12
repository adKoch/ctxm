//! `ctxm update --all <template>` (TSK-016): it stops at the first project left with conflicts,
//! flags missing and unmanaged projects, and warns about uncommitted changes before asking.

use std::fs;
use std::path::Path;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::update_all_sandbox::Machine;
use ctxm_e2e::update_sandbox::{next_claude_md, FIRST_RULES, FIRST_STYLE};
use git2::{IndexAddOption, Repository, Signature};

#[test]
fn the_run_stops_at_a_conflict_and_leaves_the_rest_not_done() {
    let machine = Machine::with_projects(&["a", "b", "c"]);
    let edited = machine
        .read("b", "CLAUDE.md")
        .replace(FIRST_RULES, "Be kind.");
    machine.write("b", "CLAUDE.md", &edited);
    next_claude_md(&machine.sandbox, "Be exact.", FIRST_STYLE);
    let c_before = machine.snapshot("c");

    let output = machine.update_all("y\ny\ny\n", &[]);

    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    assert!(machine.read("a", "CLAUDE.md").contains("Be exact."));
    assert!(machine.read("b", "CLAUDE.md").contains("<<<<<<< ours"));
    assert_eq!(machine.snapshot("c"), c_before);
    let stdout = stdout_of(&output);
    let [a, b, c] = ["a", "b", "c"].map(|name| machine.project(name).display().to_string());
    for line in [
        format!("  updated      {a}\n"),
        format!("  conflicts    {b}\n"),
        format!("  not-done     {c}\n"),
    ] {
        assert!(stdout.contains(&line), "{line} in:\n{stdout}");
    }
    assert_eq!(stderr_of(&output).matches("Apply?").count(), 2);
}

#[test]
fn missing_and_unmanaged_projects_are_flagged_and_skipped() {
    let machine = Machine::with_projects(&["a", "b", "c"]);
    fs::remove_dir_all(machine.project("a")).expect("project a deleted");
    fs::remove_dir_all(machine.project("b").join(".ctxm")).expect("history of b removed");
    next_claude_md(&machine.sandbox, FIRST_RULES, "Plain words.");

    let output = machine.update_all("y\n", &[]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    assert!(
        stdout.contains("Skipped: the folder no longer exists."),
        "{stdout}"
    );
    assert!(
        stdout.contains("Skipped: it is not managed by ctxm"),
        "{stdout}"
    );
    let [a, b, c] = ["a", "b", "c"].map(|name| machine.project(name).display().to_string());
    assert!(
        stdout.contains(&format!("  missing      {a}\n")),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("  not-managed  {b}\n")),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("  updated      {c}\n")),
        "{stdout}"
    );
    assert!(
        !stderr_of(&output).contains("error:"),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn uncommitted_changes_are_warned_about_after_the_review_before_the_question() {
    let machine = Machine::with_projects(&["a"]);
    commit_everything(&machine.project("a"));
    machine.write("a", "old.md", "# Old, edited\n");
    next_claude_md(&machine.sandbox, FIRST_RULES, "Plain words.");

    let output = machine.update_all("n\n", &[]);

    assert_eq!(exit_code(&output), 3, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let plan = stdout.find("\nplan ").expect("a review");
    let warning = stdout.find("warning: this project has uncommitted changes in git");
    assert!(warning.is_some_and(|at| at > plan), "{stdout}");
    let porcelain = machine.update_all("n\n", &["--porcelain"]);
    let a = machine.project("a").display().to_string();
    let record = format!("working-tree\t{a}\tuncommitted\n");
    assert!(
        stdout_of(&porcelain).contains(&record),
        "{}",
        stdout_of(&porcelain)
    );
}

/// Makes the project a git working tree with everything committed.
fn commit_everything(project: &Path) {
    let repository = Repository::init(project).expect("git init");
    let mut index = repository.index().expect("index");
    index
        .add_all(["*"], IndexAddOption::DEFAULT, None)
        .expect("added");
    index.write().expect("index written");
    let tree = repository
        .find_tree(index.write_tree().expect("tree"))
        .expect("tree");
    let author = Signature::now("test", "test@localhost").expect("signature");
    repository
        .commit(Some("HEAD"), &author, &author, "first", &tree, &[])
        .expect("committed");
}
