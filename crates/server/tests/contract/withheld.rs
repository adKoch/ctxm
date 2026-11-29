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

// catches: a denylisted file's content reaching a field of the `getIncoming` reply other than
// its lines.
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
    let text = reply.text();
    assert!(!text.contains("KEY") && !text.contains("OTHER"), "{text}");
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

/// A mark no reply holds unless a file's content reached it.
const MARK: &str = "WITHHELD-MARK-4f1c9e";

/// Template `marked` (`.env` and `notes.md`, the same text holding the mark) applied to the
/// project, which edits both, the mark kept in the new lines too.
fn marked_and_edited() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    let entries = "[[entry]]\nfragment = \"marked/.env\"\ntarget = \".env\"\n\n[[entry]]\nfragment = \"marked/notes.md\"\ntarget = \"notes.md\"\n";
    sandbox.template("marked", entries);
    let before = format!("KEY={MARK}-before\n");
    let after = format!("KEY={MARK}-after\n");
    sandbox.fragment("marked/.env", before.as_bytes());
    sandbox.fragment("marked/notes.md", before.as_bytes());
    sandbox.commit();
    let applied = sandbox.answering("y\n", &["apply", "marked"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    sandbox.project_file(".env", after.as_bytes());
    sandbox.project_file("notes.md", after.as_bytes());
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn local_diff_of(
    sandbox: &ApplySandbox,
    server: &Served,
    file: &str,
) -> (serde_json::Value, String) {
    let query = format!("{}&file={}", project_query(sandbox), encoded(file));
    let reply = server.get(&format!("/projects/diff{query}"));
    (contract().check("getLocalDiff", &reply), reply.text())
}

// catches: the content of a denylisted file's local edit reaching the `getLocalDiff` reply.
#[test]
fn a_denylisted_files_local_diff_reply_never_holds_its_content() {
    let (sandbox, server) = marked_and_edited();
    let (body, text) = local_diff_of(&sandbox, &server, ".env");
    assert_eq!(body["files"][0]["withheld"], json!(true), "{text}");
    assert!(!text.contains(MARK), "{text}");
}

// catches: a denylisted file's content reaching the all-files `getLocalDiff` reply, where the
// plain file beside it holds the same text.
#[test]
fn the_all_files_local_diff_reply_holds_the_mark_only_in_the_plain_files_lines() {
    let (sandbox, server) = marked_and_edited();
    let reply = server.get(&format!("/projects/diff{}", project_query(&sandbox)));
    let body = contract().check("getLocalDiff", &reply);
    let files = body["files"].as_array().unwrap();
    let file = |path: &str| files.iter().find(|file| file["path"]["raw"] == path);
    let env = file(".env").expect("listed");
    assert_eq!(
        (&env["withheld"], &env["lines"]),
        (&json!(true), &json!([]))
    );
    let plain = strings(&file("notes.md").expect("listed")["lines"]);
    let in_plain: usize = plain.iter().map(|line| line.matches(MARK).count()).sum();
    let text = reply.text();
    assert!(in_plain > 0, "{plain:?}");
    assert_eq!(text.matches(MARK).count(), in_plain, "{text}");
}

// catches: a fixture whose mark no reply shows, so the test above would pass on a leak.
#[test]
fn a_plain_files_local_diff_reply_holds_the_same_content() {
    let (sandbox, server) = marked_and_edited();
    let (body, text) = local_diff_of(&sandbox, &server, "notes.md");
    assert_eq!(body["files"][0]["withheld"], json!(false), "{text}");
    let shown = strings(&body["files"][0]["lines"]);
    assert!(shown.iter().any(|line| line.contains(MARK)), "{shown:?}");
}
