//! Format-2 rendered targets that land on denylisted paths (`.env`, `*.key`), including expanded
//! directory-fragment children, are withheld (`withheld: true`, no content, diff or line sources)
//! across `getLocalDiff`, `getIncoming`, and `getDraftPreview` (`docs/api/README.md`, Denylist).

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::server_sandbox::{encoded, Served};
use serde_json::json;

use super::oracle::contract;

const SECRET_MARK: &str = "RENDERED-SECRET-MARK-9b2a7d";

const RENDERED_SECRETS_TOML: &str = "\
[template]
format = 2

[presets.env]
file_target = \".env\"
dir_target = \"keys\"

[[entry]]
fragment = \"rendered/plain.txt\"
target = \"{{ file_target }}\"
merge-type = \"replace\"

[[entry]]
fragment = \"rendered/dir\"
target = \"{{ dir_target }}\"
merge-type = \"replace\"

[[entry]]
fragment = \"rendered/README.md\"
target = \"README.md\"
merge-type = \"replace\"
";

fn rendered_secrets_applied() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rendered", RENDERED_SECRETS_TOML);
    let before = format!("SECRET={SECRET_MARK}-v1\n");
    let after = format!("SECRET={SECRET_MARK}-v2\n");
    sandbox.fragment("rendered/plain.txt", before.as_bytes());
    sandbox.fragment("rendered/dir/prod.key", before.as_bytes());
    sandbox.fragment("rendered/README.md", b"# Public\n");
    sandbox.commit();

    let add = sandbox.run(&["draft", "add", "rendered", "-p", "env"]);
    assert_eq!(exit_code(&add), 0, "{}", stderr_of(&add));
    let id = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    let applied = sandbox.run(&["apply", "--yes", &id]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));

    sandbox.project_file(".env", format!("SECRET={SECRET_MARK}-local\n").as_bytes());
    sandbox.project_file(
        "keys/prod.key",
        format!("SECRET={SECRET_MARK}-local\n").as_bytes(),
    );
    sandbox.fragment("rendered/plain.txt", after.as_bytes());
    sandbox.fragment("rendered/dir/prod.key", after.as_bytes());
    sandbox.fragment("rendered/README.md", b"# Public v2\n");
    sandbox.commit();

    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn project_query(sandbox: &ApplySandbox) -> String {
    let project = std::fs::canonicalize(sandbox.project()).expect("project exists");
    format!("?project={}", encoded(&project.to_string_lossy()))
}

// catches: a format-2 rendered target (`.env`) or expanded directory-fragment child (`keys/prod.key`)
// leaking its content or diff through `getLocalDiff`.
#[test]
fn rendered_denylisted_targets_and_dir_children_are_withheld_in_local_diff() {
    let (sandbox, server) = rendered_secrets_applied();
    let reply = server.get(&format!("/projects/diff{}", project_query(&sandbox)));
    let body = contract().check("getLocalDiff", &reply);
    let files = body["files"].as_array().unwrap();
    for denied in [".env", "keys/prod.key"] {
        let found = files
            .iter()
            .find(|file| file["path"]["raw"] == denied)
            .unwrap_or_else(|| panic!("{denied} must be listed: {body}"));
        assert_eq!(
            (&found["withheld"], &found["lines"]),
            (&json!(true), &json!([])),
            "{denied}"
        );
    }
    assert!(!reply.text().contains(SECRET_MARK), "{}", reply.text());
}

// catches: a format-2 rendered target (`.env`) or expanded directory-fragment child (`keys/prod.key`)
// leaking its diff through `getIncoming`.
#[test]
fn rendered_denylisted_targets_and_dir_children_are_withheld_in_incoming() {
    let (sandbox, server) = rendered_secrets_applied();
    let reply = server.get(&format!("/projects/incoming{}", project_query(&sandbox)));
    let body = contract().check("getIncoming", &reply);
    let files = body["files"].as_array().unwrap();
    for denied in [".env", "keys/prod.key"] {
        let found = files
            .iter()
            .find(|file| file["path"]["raw"] == denied)
            .unwrap_or_else(|| panic!("{denied} must be listed: {body}"));
        assert_eq!(found["withheld"], json!(true), "{denied}");
    }
    assert!(!reply.text().contains(SECRET_MARK), "{}", reply.text());
}

// catches: a format-2 rendered target (`.env`) or expanded directory-fragment child (`keys/prod.key`)
// leaking its content, line sources, or diff through `getDraftPreview`.
#[test]
fn rendered_denylisted_targets_and_dir_children_are_withheld_in_draft_preview() {
    let (sandbox, server) = rendered_secrets_applied();
    sandbox.project_file("notes.md", b"# Notes\n");
    let drafted = sandbox.run(&["draft", "add-file", "notes.md", "--target", "NOTES.md"]);
    assert_eq!(exit_code(&drafted), 0, "{}", stderr_of(&drafted));

    let reply = server.get(&format!("/projects/draft{}", project_query(&sandbox)));
    let body = contract().check("getDraftPreview", &reply);
    let files = body["files"].as_array().unwrap();
    for denied in [".env", "keys/prod.key"] {
        let found = files
            .iter()
            .find(|file| file["path"]["raw"] == denied)
            .unwrap_or_else(|| panic!("{denied} must be listed: {body}"));
        assert_eq!(
            (
                &found["withheld"],
                &found["content"],
                &found["lineSources"],
                &found["diff"],
            ),
            (&json!(true), &json!(null), &json!([]), &json!([])),
            "{denied}"
        );
    }
    assert!(!reply.text().contains(SECRET_MARK), "{}", reply.text());
}
