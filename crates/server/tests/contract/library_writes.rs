//! `composeTemplate`: one library commit per compose, by link or by copy, and nothing stored
//! after a refusal.

use serde_json::json;

use super::cli::records;
use super::library::library;
use super::oracle::contract;

#[test]
fn a_template_composed_by_link_is_one_commit_that_ctxm_show_flattens() {
    let (sandbox, server) = library();
    let commits = sandbox.library.commit_count();
    let reply = server.post(
        "/templates/compose",
        r#"{"name":"team","join":"link","sources":["rust"]}"#,
    );
    assert_eq!(reply.status, 201, "{}", reply.text());
    let body = contract().check("composeTemplate", &reply);
    assert_eq!(
        (&body["join"], &body["forkedFrom"]),
        (&json!("link"), &json!([]))
    );
    assert_eq!(body["commit"], sandbox.library.head());
    assert_eq!(sandbox.library.commit_count(), commits + 1);
    let shown = sandbox.run(&["--porcelain", "show", "team"]);
    assert_eq!(records(&shown, "entry").len(), 3);
}

#[test]
fn a_template_composed_by_copy_records_where_it_was_forked_from() {
    let (sandbox, server) = library();
    let source_commit = sandbox.library.head();
    let reply = server.post(
        "/templates/compose",
        r#"{"name":"own","join":"copy","sources":["rust"]}"#,
    );
    let body = contract().check("composeTemplate", &reply);
    let forked = format!("rust@{source_commit}");
    assert_eq!(
        body["forkedFrom"],
        json!([{"raw": forked, "shown": forked}])
    );
    let listed = contract().check("listTemplates", &server.get("/templates"));
    let own = listed["templates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"]["raw"] == "own");
    assert_eq!(own.expect("listed")["madeByCopy"], true);
}

/// A request body, the status and the word of its refusal.
struct Refusal(&'static str, u16, &'static str);

const REFUSALS: [Refusal; 7] = [
    Refusal(
        r#"{"name":"rust","join":"link","sources":["docs"]}"#,
        409,
        "template-exists",
    ),
    Refusal(
        r#"{"name":"x","join":"copy","sources":[]}"#,
        400,
        "no-sources",
    ),
    Refusal(
        r#"{"name":"x","join":"link","sources":["rust","rust"]}"#,
        400,
        "duplicate-source",
    ),
    Refusal(
        r#"{"name":"../x","join":"link","sources":["rust"]}"#,
        400,
        "invalid-name",
    ),
    Refusal(
        r#"{"name":"x","join":"link","sources":["nothing"]}"#,
        422,
        "library-error",
    ),
    Refusal(
        r#"{"name":"x","join":"merge","sources":["rust"]}"#,
        400,
        "bad-request",
    ),
    Refusal(
        r#"{"name":"x","join":"link","sources":["rust"],"extra":1}"#,
        400,
        "bad-request",
    ),
];

#[test]
fn a_refused_compose_stores_nothing() {
    let (sandbox, server) = library();
    let head = sandbox.library.head();
    for Refusal(body, status, word) in REFUSALS {
        let reply = server.post("/templates/compose", body);
        assert_eq!(reply.status, status, "{body}: {}", reply.text());
        assert_eq!(
            contract().check("composeTemplate", &reply)["error"],
            word,
            "{body}"
        );
    }
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}

#[test]
fn a_name_git_cannot_store_is_an_invalid_name_and_stores_nothing() {
    let (sandbox, server) = library();
    let head = sandbox.library.head();
    for name in [".git", "team/.git", ".GIT/x"] {
        for join in ["copy", "link"] {
            let body = json!({"name": name, "join": join, "sources": ["rust"]}).to_string();
            let reply = server.post("/templates/compose", &body);
            assert_eq!(reply.status, 400, "{body}: {}", reply.text());
            let refused = contract().check("composeTemplate", &reply);
            assert_eq!(refused["error"], "invalid-name", "{body}");
            assert!(reply.text().contains("`.git`"), "{}", reply.text());
        }
    }
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}
