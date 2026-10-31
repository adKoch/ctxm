//! `setTemplateDescription`: a description read at `getTemplate`'s commit is one library commit,
//! read back by `getTemplate` and `listTemplates`; every refusal answers the contract and writes
//! nothing.

use serde_json::json;

use super::library::library;
use super::oracle::contract;

const DESCRIPTION: &str = "# Docs\n\nFor *every* crate.";

#[test]
fn a_description_read_at_the_template_commit_is_saved_and_read_back() {
    let (sandbox, server) = library();
    let read = contract().check("getTemplate", &server.get("/templates/detail?name=docs"));
    assert_eq!(read["commit"], sandbox.library.head());
    let request = json!({"name": "docs", "readAt": read["commit"], "description": DESCRIPTION});
    let reply = server.post("/templates/description", &request.to_string());
    assert_eq!(reply.status, 200, "{}", reply.text());
    let saved = contract().check("setTemplateDescription", &reply);
    assert_eq!(saved["commit"], sandbox.library.head());
    assert_ne!(saved["commit"], read["commit"]);
    let detail = contract().check("getTemplate", &server.get("/templates/detail?name=docs"));
    assert_eq!(detail["description"], saved["description"]);
    assert_eq!(detail["description"]["raw"], DESCRIPTION);
    assert_eq!(detail["commit"], saved["commit"]);
}

#[test]
fn every_refused_description_answers_the_contract_and_writes_nothing() {
    let (sandbox, server) = library();
    let head = sandbox.library.head();
    for (body, status, word) in refusals(&head) {
        let reply = server.post("/templates/description", &body.to_string());
        assert_eq!(reply.status, status, "{body}: {}", reply.text());
        let refused = contract().check("setTemplateDescription", &reply);
        assert_eq!(refused["error"], word, "{body}");
    }
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}

/// A request body, the status and the word of its refusal, read at `head`.
fn refusals(head: &str) -> Vec<(serde_json::Value, u16, &'static str)> {
    let older = "0".repeat(40);
    vec![
        (
            json!({"name": "../x", "readAt": head, "description": "x"}),
            400,
            "invalid-name",
        ),
        (
            json!({"name": "docs/.git", "readAt": head, "description": "x"}),
            400,
            "invalid-name",
        ),
        (
            json!({"name": "../x", "readAt": older, "description": "x"}),
            400,
            "invalid-name",
        ),
        (
            json!({"name": "docs", "readAt": older, "description": "x"}),
            409,
            "library-changed",
        ),
        (
            json!({"name": "nothing", "readAt": head, "description": "x"}),
            404,
            "template-not-found",
        ),
        (
            json!({"name": "docs", "readAt": head, "description": 1}),
            400,
            "bad-request",
        ),
        (json!({"name": "docs", "readAt": head}), 400, "bad-request"),
        (
            json!({"name": "docs", "readAt": head, "description": "x", "extra": 1}),
            400,
            "bad-request",
        ),
    ]
}
