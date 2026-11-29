//! The note `ctxm update --all` leaves when a project's clashes could not be read (REQ-010 d;
//! behaviour `use-two-versions`): stdout names the project in a heading, stderr is read apart
//! from it, so the note names the project too.

use std::fs;

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::unread_clashes::clash_whose_remedy_release_is_lost;

// catches: the note of unread clashes in `update --all` not naming the project, so stderr alone
// cannot tell whose clashes were left out; or the update stopping or writing for it.
#[test]
fn update_all_names_the_project_whose_clashes_it_could_not_read() {
    let sandbox = clash_whose_remedy_release_is_lost();
    let project = fs::canonicalize(sandbox.project()).expect("the project exists");
    let before = snapshots(&sandbox, sandbox.home());

    let output = sandbox.answering_in(
        sandbox.home(),
        "",
        &["update", "--all", "godot", "--dry-run"],
    );

    let stderr = stderr_of(&output);
    assert_eq!(exit_code(&output), 0, "{stderr}");
    let named = format!(
        "note: version clashes left out in project \"{}\": ",
        project.display()
    );
    let notes: Vec<&str> = stderr
        .lines()
        .filter(|line| line.contains(&named))
        .collect();
    assert_eq!(notes.len(), 1, "{stderr}");
    assert!(
        notes[0].starts_with(&named) && notes[0].len() < 400,
        "{stderr}"
    );
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}
