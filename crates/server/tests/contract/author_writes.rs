//! `createTemplate` and `saveTemplate`: a new template or an edit read at a commit is stored as one
//! library commit, the answer says what was stored, and `ctxm show` and the editor's read see it.

use serde_json::{json, Value};

use super::author_support::{authoring, kept, save, written};
use super::cli::records;
use super::oracle::contract;

const HOOK: &str = "#!/bin/sh\ncargo test\n";

/// A new template `base`: its rules and an executable hook.
fn base(read_at: &str) -> Value {
    let mut hook = written("hooks/check.sh", HOOK, ".claude/hooks/check.sh");
    hook["executable"] = json!(true);
    let mut request = save(
        "base",
        read_at,
        json!([written("CLAUDE.md", "# Base\n", "CLAUDE.md"), hook]),
    );
    request["description"] = json!("# Base\nShared rules.");
    request["variables"] = json!([{"name": "lang", "value": "rust"}]);
    request
}

#[test]
fn a_new_template_is_one_commit_that_ctxm_show_flattens() {
    let (sandbox, server) = authoring();
    let commits = sandbox.library.commit_count();
    let reply = server.post("/templates/new", &base(&sandbox.library.head()).to_string());
    assert_eq!(reply.status, 201, "{}", reply.text());
    let body = contract().check("createTemplate", &reply);
    assert_eq!(
        (&body["change"], &body["commit"]),
        (&json!("created"), &json!(sandbox.library.head()))
    );
    assert_eq!(sandbox.library.commit_count(), commits + 1);
    let written: Vec<&Value> = body["written"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| &path["raw"])
        .collect();
    assert_eq!(
        written,
        [&json!("base/CLAUDE.md"), &json!("base/hooks/check.sh")]
    );
    assert_eq!(body["entries"][1]["marks"], json!(["executable", "script"]));
    assert_eq!(body["codeRunningEntries"], 1);
    let shown = sandbox.run(&["--porcelain", "show", "base"]);
    assert_eq!(records(&shown, "entry").len(), 2);
}

#[test]
fn a_new_template_reads_back_for_editing_as_it_was_sent() {
    let (sandbox, server) = authoring();
    server.post("/templates/new", &base(&sandbox.library.head()).to_string());
    let read = contract().check(
        "getTemplateForEditing",
        &server.get("/templates/edit?name=base"),
    );
    assert_eq!(read["description"]["raw"], "# Base\nShared rules.");
    assert_eq!(read["variables"][0]["name"]["raw"], "lang");
    assert_eq!(read["entries"][1]["content"]["text"], HOOK);
    assert_eq!(read["entries"][1]["ownPath"]["raw"], "hooks/check.sh");
    assert_eq!(read["entries"][1]["executable"], true);
}

#[test]
fn an_edit_writes_what_changed_and_removes_a_dropped_own_file() {
    let (sandbox, server) = authoring();
    let read = contract().check(
        "getTemplateForEditing",
        &server.get("/templates/edit?name=rust"),
    );
    let entries = json!([
        written("CLAUDE.md", "# Rules\n", "CLAUDE.md"),
        kept("rust/check.sh", "check.sh"),
    ]);
    let reply = server.post(
        "/templates/edit",
        &save("rust", read["commit"].as_str().unwrap(), entries).to_string(),
    );
    assert_eq!(reply.status, 200, "{}", reply.text());
    let body = contract().check("saveTemplate", &reply);
    assert_eq!(body["change"], "changed");
    assert_eq!(
        body["written"],
        json!([{"raw": "rust/CLAUDE.md", "shown": "rust/CLAUDE.md"}])
    );
    assert_eq!(
        body["removed"],
        json!([{"raw": "rust/old.md", "shown": "rust/old.md"}])
    );
    assert_eq!(body["commit"], sandbox.library.head());
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
    let shown = sandbox.run(&["--porcelain", "show", "rust"]);
    assert_eq!(records(&shown, "entry").len(), 2);
}

#[test]
fn a_template_sent_back_unchanged_writes_nothing() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    let entries = json!([
        kept("skills/review", ".claude/skills/review"),
        kept("secrets/.env", ".env")
    ]);
    let mut request = save("kit", &head, entries);
    request["entries"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"kind": "link", "template": "rust"}));
    let reply = server.post("/templates/edit", &request.to_string());
    let body = contract().check("saveTemplate", &reply);
    assert_eq!(
        (&body["change"], &body["commit"]),
        (&json!("unchanged"), &json!(head))
    );
    assert_eq!(sandbox.library.head(), head);
}
