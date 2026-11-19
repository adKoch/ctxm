//! A denylisted managed file (`.env`) is listed with its state, its content and diff withheld
//! (`docs/api/README.md`, Denylist), in a draft's preview too, while `ctxm diff` still shows it.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::server_sandbox::{encoded, Served};
use serde_json::json;

use super::cli::{lines, strings};
use super::oracle::contract;

const SECRETS: &str = "[[entry]]\nfragment = \"secrets/.env\"\ntarget = \".env\"\n\n[[entry]]\nfragment = \"secrets/README.md\"\ntarget = \"README.md\"\n";

/// Template `secrets` (`.env` and a README) applied to the project, which edits its `.env`; the
/// library then changes both fragments.
fn secrets_applied() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("secrets", SECRETS);
    sandbox.fragment("secrets/.env", b"KEY=1\n");
    sandbox.fragment("secrets/README.md", b"# Secrets\n");
    sandbox.commit();
    let applied = sandbox.answering("y\n", &["apply", "secrets"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    sandbox.project_file(".env", b"KEY=2\n");
    sandbox.fragment("secrets/.env", b"KEY=1\nOTHER=3\n");
    sandbox.fragment("secrets/README.md", b"# Secrets\nRead me.\n");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn project_query(sandbox: &ApplySandbox) -> String {
    let project = std::fs::canonicalize(sandbox.project()).expect("the project exists");
    format!("?project={}", encoded(&project.to_string_lossy()))
}

#[test]
fn a_denylisted_files_local_diff_is_withheld() {
    let (sandbox, server) = secrets_applied();
    let reply = server.get(&format!(
        "/projects/diff{}&file=.env",
        project_query(&sandbox)
    ));
    let body = contract().check("getLocalDiff", &reply);
    let file = &body["files"][0];
    assert_eq!(
        (&file["state"], &file["withheld"], &file["lines"]),
        (&json!("modified"), &json!(true), &json!([]))
    );
    assert!(
        !lines(&sandbox.run(&["diff", ".env"])).is_empty(),
        "the CLI still shows it"
    );
}

#[test]
fn a_denylisted_files_incoming_diff_is_withheld() {
    let (sandbox, server) = secrets_applied();
    let reply = server.get(&format!("/projects/incoming{}", project_query(&sandbox)));
    let body = contract().check("getIncoming", &reply);
    let env = body["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"]["raw"] == ".env");
    assert_eq!(env.expect("listed")["withheld"], true);
    let shown = strings(&body["lines"]);
    assert!(
        shown.iter().any(|line| line == "+++ b/README.md"),
        "{shown:?}"
    );
    assert!(
        !shown
            .iter()
            .any(|line| line.contains(".env") || line.contains("KEY")),
        "{shown:?}"
    );
}

#[test]
fn a_denylisted_files_draft_preview_withholds_its_content_lines_and_diff() {
    let (sandbox, server) = secrets_applied();
    sandbox.project_file("notes.md", b"# Notes\n");
    let own = ["draft", "add-file", "notes.md", "--target", "NOTES.md"];
    let drafted = sandbox.run(&own);
    assert_eq!(exit_code(&drafted), 0, "{}", stderr_of(&drafted));

    let reply = server.get(&format!("/projects/draft{}", project_query(&sandbox)));

    let body = contract().check("getDraftPreview", &reply);
    let files = body["files"].as_array().unwrap();
    let file = |path: &str| files.iter().find(|file| file["path"]["raw"] == path);
    let env = file(".env").expect("listed");
    let withheld = [
        &env["withheld"],
        &env["content"],
        &env["lineSources"],
        &env["diff"],
    ];
    assert_eq!(
        withheld,
        [&json!(true), &json!(null), &json!([]), &json!([])]
    );
    let readme = file("README.md").expect("listed");
    assert_eq!(
        (&readme["withheld"], &readme["content"]["encoding"]),
        (&json!(false), &json!("utf-8"))
    );
    assert!(!reply.text().contains("KEY"), "{}", reply.text());
}
