//! `composeTemplate`: one library commit per compose, each source followed (by link) or copied,
//! and nothing stored after a refusal, a clash between a copied and a followed source included.

use serde_json::{json, Value};

use super::cli::records;
use super::library::library;
use super::oracle::contract;

fn sources(follow: bool) -> Value {
    json!([{"template": "rust", "follow": follow}])
}

#[test]
fn a_template_following_its_source_is_one_commit_that_ctxm_show_flattens() {
    let (sandbox, server) = library();
    let commits = sandbox.library.commit_count();
    let body = json!({"name": "team", "sources": sources(true)}).to_string();
    let reply = server.post("/templates/compose", &body);
    assert_eq!(reply.status, 201, "{}", reply.text());
    let body = contract().check("composeTemplate", &reply);
    let rust = json!({"raw": "rust", "shown": "rust"});
    assert_eq!(body["sources"], json!([{"template": rust, "follow": true}]));
    assert_eq!(
        (&body["forkedFrom"], &body["description"]),
        (&json!([]), &Value::Null)
    );
    assert_eq!(body["commit"], sandbox.library.head());
    assert_eq!(sandbox.library.commit_count(), commits + 1);
    let shown = sandbox.run(&["--porcelain", "show", "team"]);
    assert_eq!(records(&shown, "entry").len(), 3);
}

#[test]
fn a_copied_source_is_recorded_where_it_was_forked_from_with_the_description() {
    let (sandbox, server) = library();
    let source_commit = sandbox.library.head();
    let description = "# Own\n\nA copy of `rust`.";
    let request = json!({"name": "own", "sources": sources(false), "description": description});
    let reply = server.post("/templates/compose", &request.to_string());
    let body = contract().check("composeTemplate", &reply);
    let forked = format!("rust@{source_commit}");
    assert_eq!(
        body["forkedFrom"],
        json!([{"raw": forked, "shown": forked}])
    );
    assert_eq!(body["description"]["raw"], description);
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

const REFUSALS: [Refusal; 9] = [
    Refusal(
        r#"{"name":"rust","sources":[{"template":"docs","follow":true}]}"#,
        409,
        "template-exists",
    ),
    Refusal(r#"{"name":"x","sources":[]}"#, 400, "no-sources"),
    Refusal(
        r#"{"name":"x","sources":[{"template":"rust","follow":true},{"template":"rust","follow":false}]}"#,
        400,
        "duplicate-source",
    ),
    Refusal(
        r#"{"name":"../x","sources":[{"template":"rust","follow":true}]}"#,
        400,
        "invalid-name",
    ),
    Refusal(
        r#"{"name":"x","sources":[{"template":"nothing","follow":false}]}"#,
        422,
        "library-error",
    ),
    Refusal(
        r#"{"name":"x","sources":[{"template":"rust","follow":false},{"template":"docs","follow":true}]}"#,
        409,
        "entry-clash",
    ),
    Refusal(
        r#"{"name":"x","join":"link","sources":["rust"]}"#,
        400,
        "bad-request",
    ),
    Refusal(r#"{"name":"x","sources":["rust"]}"#, 400, "bad-request"),
    Refusal(
        r#"{"name":"x","sources":[{"template":"rust","follow":true,"extra":1}]}"#,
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
        for follow in [false, true] {
            let body = json!({"name": name, "sources": sources(follow)}).to_string();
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
