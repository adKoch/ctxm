//! Milestone 2 of 0.5 (TSK-109, REQ-005 §2.3): adding the same folder twice is refused naming a
//! file and changes nothing, and what a folder add stored applies into a project.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};

fn sandbox_with_kit() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", "");
    sandbox.commit();
    sandbox.project_file("kit/CLAUDE.md", b"# Notes\n");
    sandbox.project_file("kit/docs/conf.toml", b"a = 1\n");
    sandbox.project_file("kit/docs/notes.txt", b"plain\n");
    sandbox
}

#[test]
fn adding_the_same_folder_twice_is_refused_naming_a_file_and_changes_nothing() {
    let sandbox = sandbox_with_kit();
    let first = sandbox.run(&["template", "add", "base", "kit"]);
    assert_eq!(exit_code(&first), 0, "{}", stderr_of(&first));
    let head = sandbox.library.head();
    let second = sandbox.run(&["template", "add", "base", "kit"]);
    assert_eq!(exit_code(&second), 1);
    assert!(stderr_of(&second).contains("base/CLAUDE.md"));
    assert_eq!(sandbox.library.head(), head);
    assert!(sandbox.library.status_lines().is_empty());
}

#[test]
fn a_template_made_from_a_folder_applies_every_file_to_a_project() {
    let sandbox = sandbox_with_kit();
    let added = sandbox.run(&["template", "add", "base", "kit"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    let applied = sandbox.answering("y\n", &["apply", "base"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    let project = sandbox.project();
    assert_eq!(
        std::fs::read(project.join("CLAUDE.md")).unwrap(),
        b"# Notes\n"
    );
    assert_eq!(
        std::fs::read(project.join("docs/conf.toml")).unwrap(),
        b"a = 1\n"
    );
    assert_eq!(
        std::fs::read(project.join("docs/notes.txt")).unwrap(),
        b"plain\n"
    );
}
