//! Release 0.4 milestone 1 demo, step 3: a template made with `ctxm template new` and `template add`
//! is a source for compose, followed or copied, and the composed template applies.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::server_sandbox::Served;

fn made_notes() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("base", "");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Notes\n\nfrom notes\n");
    for arguments in [
        vec!["template", "new", "notes", "--description", "Notes"],
        vec![
            "template",
            "add",
            "notes",
            "CLAUDE.md",
            "--target",
            "CLAUDE.md",
            "--merge-type",
            "markdown-merge",
        ],
    ] {
        let output = sandbox.run(&arguments);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    }
    sandbox
}

fn compose(server: &Served, follow: bool) {
    let body = format!(
        r#"{{"name":"game","sources":[{{"template":"notes","follow":{follow}}}],"description":"g"}}"#
    );
    let reply = server.post("/templates/compose", &body);
    assert_eq!(reply.status, 201, "{}", reply.text());
}

#[test]
fn a_copied_source_made_by_the_cli_composes_and_applies() {
    let sandbox = made_notes();
    let server = Served::start(&sandbox);
    compose(&server, false);
    assert!(sandbox.library.status_lines().is_empty());
    let shown = stdout_of(&sandbox.run(&["show", "game"]));
    assert!(shown.contains("CLAUDE.md"), "{shown}");
    std::fs::remove_file(sandbox.project().join("CLAUDE.md")).unwrap();
    let applied = sandbox.answering("y\n", &["apply", "game"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    assert_eq!(sandbox.read("CLAUDE.md"), "# Notes\n\nfrom notes\n");
}

#[test]
fn a_followed_source_made_by_the_cli_is_followed_and_applies() {
    let sandbox = made_notes();
    let server = Served::start(&sandbox);
    compose(&server, true);
    let listed = stdout_of(&sandbox.run(&["templates"]));
    assert!(
        listed.contains("game") && listed.contains("notes"),
        "{listed}"
    );
    std::fs::remove_file(sandbox.project().join("CLAUDE.md")).unwrap();
    let applied = sandbox.answering("y\n", &["apply", "game"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    assert_eq!(sandbox.read("CLAUDE.md"), "# Notes\n\nfrom notes\n");
}
