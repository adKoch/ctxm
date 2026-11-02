//! `getTemplateForEditing`: a local template with each entry's content, target, merge type,
//! `render` and code marks, its variables, description and the commit read; refused as the other
//! template reads are.

use serde_json::json;

use super::author_support::authoring;
use super::oracle::contract;

#[test]
fn a_template_is_read_for_editing_with_its_contents_marks_and_commit() {
    let (sandbox, server) = authoring();
    let body = contract().check(
        "getTemplateForEditing",
        &server.get("/templates/edit?name=rust"),
    );
    assert_eq!(body["commit"], sandbox.library.head());
    assert_eq!(body["variables"][0]["value"]["raw"], "core");
    let claude = &body["entries"][0];
    let fragment = contract().check("getFragment", &server.get("/fragments?path=rust/CLAUDE.md"));
    assert_eq!(claude["content"], fragment["content"]);
    assert_eq!(
        (
            &claude["kind"],
            &claude["ownPath"]["raw"],
            &claude["target"]["raw"]
        ),
        (&json!("file"), &json!("CLAUDE.md"), &json!("CLAUDE.md"))
    );
    assert_eq!(
        (&claude["mergeType"], &claude["render"], &claude["marks"]),
        (&json!("markdown-merge"), &json!(true), &json!([]))
    );
    let check = &body["entries"][1];
    assert_eq!(check["executable"], true);
    assert_eq!(check["marks"], json!(["executable", "script"]));
    assert_eq!(check["mergeType"], json!(null));
}

#[test]
fn a_link_a_directory_and_a_denylisted_file_are_read_without_secret_content() {
    let (_sandbox, server) = authoring();
    let body = contract().check(
        "getTemplateForEditing",
        &server.get("/templates/edit?name=kit"),
    );
    let entries = &body["entries"];
    assert_eq!(
        entries[0],
        json!({"kind": "link", "template": {"raw": "rust", "shown": "rust"}})
    );
    assert_eq!(entries[1]["kind"], "directory");
    assert_eq!(entries[1]["files"][0]["raw"], "skills/review/SKILL.md");
    assert_eq!(entries[1]["ownPath"], json!(null));
    assert_eq!(
        (&entries[2]["withheld"], &entries[2]["content"]),
        (&json!(true), &json!(null))
    );
    assert!(!server
        .get("/templates/edit?name=kit")
        .text()
        .contains("KEY=1"));
}

#[test]
fn a_name_that_is_no_local_template_or_is_malformed_is_refused() {
    let (_sandbox, server) = authoring();
    let cases = [
        ("nothing", 404, "template-not-found"),
        ("../x", 400, "invalid-name"),
    ];
    for (name, status, word) in cases {
        let reply = server.get(&format!("/templates/edit?name={name}"));
        assert_eq!(reply.status, status, "{name}: {}", reply.text());
        let refused = contract().check("getTemplateForEditing", &reply);
        assert_eq!(refused["error"], word, "{name}");
    }
}
