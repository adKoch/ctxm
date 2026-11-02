//! Every refusal of `createTemplate` and `saveTemplate` answers a word the contract lists, with
//! its reason, and writes nothing.

use serde_json::{json, Value};

use super::author_support::{authoring, kept, rules, save, written};
use super::oracle::contract;

/// An operation, a request body, and the status and word of its refusal.
struct Refusal {
    operation: (&'static str, &'static str),
    body: Value,
    status: u16,
    word: &'static str,
}

const CREATE: (&str, &str) = ("createTemplate", "/templates/new");
const SAVE: (&str, &str) = ("saveTemplate", "/templates/edit");

fn refusal(
    operation: (&'static str, &'static str),
    body: Value,
    (status, word): (u16, &'static str),
) -> Refusal {
    Refusal {
        operation,
        body,
        status,
        word,
    }
}

fn malformed(head: &str) -> Vec<Refusal> {
    let mut extra = save("x", head, rules("a"));
    extra["extra"] = json!(1);
    let mut twice = save("x", head, rules("a"));
    twice["variables"] = json!([{"name": "a", "value": "1"}, {"name": "a", "value": "2"}]);
    let mut base64 = rules("a");
    base64[0]["content"] = json!({"encoding": "base64", "text": "*"});
    let bad = (400, "bad-request");
    vec![
        refusal(CREATE, extra, bad),
        refusal(CREATE, twice, bad),
        refusal(CREATE, save("x", head, base64), bad),
        refusal(CREATE, save("x", head, json!([{"kind": "copied"}])), bad),
        refusal(
            CREATE,
            json!({"name": "x", "readAt": head, "variables": []}),
            bad,
        ),
        refusal(
            CREATE,
            save("../x", head, rules("a")),
            (400, "invalid-name"),
        ),
        refusal(
            SAVE,
            save("rust/.git", head, rules("a")),
            (400, "invalid-name"),
        ),
        refusal(
            CREATE,
            save("x", head, json!([written(".env", "K=1", "env")])),
            (403, "denied-path"),
        ),
        refusal(
            SAVE,
            save("rust", head, json!([written("k", "K", "a.pem")])),
            (403, "denied-path"),
        ),
        refusal(
            CREATE,
            save("x", &"0".repeat(40), rules("a")),
            (409, "library-changed"),
        ),
        refusal(
            SAVE,
            save("rust", &"0".repeat(40), rules("a")),
            (409, "library-changed"),
        ),
    ]
}

fn planned(head: &str) -> Vec<Refusal> {
    let mut unknown_type = rules("a");
    unknown_type[0]["mergeType"] = json!("nonsense");
    let library_error = (422, "library-error");
    vec![
        refusal(
            CREATE,
            save("rust", head, rules("a")),
            (409, "template-exists"),
        ),
        refusal(
            SAVE,
            save("nothing", head, rules("a")),
            (404, "template-not-found"),
        ),
        refusal(
            CREATE,
            save("x", head, json!([written("a", "a", "../out")])),
            library_error,
        ),
        refusal(
            CREATE,
            save("x", head, json!([written("a", "a", ".git/hooks/x")])),
            library_error,
        ),
        refusal(CREATE, save("x", head, unknown_type), library_error),
        refusal(
            CREATE,
            save("x", head, json!([{"kind": "link", "template": "gone"}])),
            library_error,
        ),
        refusal(
            CREATE,
            save("x", head, json!([kept("rust/old.md", "old.md")])),
            (409, "not-kept"),
        ),
        refusal(
            SAVE,
            save("rust", head, json!([kept("secrets/.env", "x")])),
            (409, "not-kept"),
        ),
        refusal(
            CREATE,
            save("rust/CLAUDE.md", head, rules("a")),
            (409, "fragment-exists"),
        ),
        refusal(
            CREATE,
            save(
                "x",
                head,
                json!([written("a", "1", "a"), written("a", "2", "b")]),
            ),
            (409, "conflicting-fragment"),
        ),
        refusal(
            CREATE,
            save(
                "x",
                head,
                json!([written("a", "1", "a"), written("a/b", "2", "b")]),
            ),
            (409, "overlapping-fragments"),
        ),
    ]
}

#[test]
fn every_refused_save_answers_the_contract_and_writes_nothing() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    for Refusal {
        operation: (id, path),
        body,
        status,
        word,
    } in malformed(&head).into_iter().chain(planned(&head))
    {
        let reply = server.post(path, &body.to_string());
        assert_eq!(reply.status, status, "{body}: {}", reply.text());
        let refused = contract().check(id, &reply);
        assert_eq!(refused["error"], word, "{body}");
        assert!(!refused["message"].as_str().unwrap().is_empty());
    }
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}
