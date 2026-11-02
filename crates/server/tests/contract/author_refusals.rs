//! Every refusal of `createTemplate` and `saveTemplate` answers a word the contract lists, with
//! its reason, and writes nothing. The table is grouped by the step of the server that refuses.

use serde_json::{json, Value};

use super::author_support::{authoring, kept, rules, save, written};
use super::oracle::contract;

/// An operation, a request body, and the status and word of its refusal.
pub struct Refusal {
    pub operation: (&'static str, &'static str),
    pub body: Value,
    pub status: u16,
    pub word: &'static str,
}

const CREATE: (&str, &str) = ("createTemplate", "/templates/new");
const SAVE: (&str, &str) = ("saveTemplate", "/templates/edit");
const BAD_REQUEST: (u16, &str) = (400, "bad-request");
const LIBRARY_ERROR: (u16, &str) = (422, "library-error");

/// Every refusal of a save, for a library read at `head` (`author_support::authoring`); a check
/// of the same draft refuses alike (`author_check.rs`).
pub fn refusals(head: &str) -> Vec<Refusal> {
    (Table { head }).all()
}

/// Builds the refusals of a library read at `head`.
struct Table<'a> {
    head: &'a str,
}

impl Table<'_> {
    fn all(&self) -> Vec<Refusal> {
        let groups = [
            self.malformed_bodies(),
            self.names_secrets_and_staleness(),
            self.taken_and_unknown_names(),
            self.unsafe_entries(),
            self.fragment_clashes(),
        ];
        groups.into_iter().flatten().collect()
    }

    fn malformed_bodies(&self) -> Vec<Refusal> {
        let mut extra = self.save("x", rules("a"));
        extra["extra"] = json!(1);
        let mut twice = self.save("x", rules("a"));
        twice["variables"] = json!([{"name": "a", "value": "1"}, {"name": "a", "value": "2"}]);
        let mut base64 = rules("a");
        base64[0]["content"] = json!({"encoding": "base64", "text": "*"});
        let no_entries = json!({"name": "x", "readAt": self.head, "variables": []});
        let unknown_kind = self.save("x", json!([{"kind": "copied"}]));
        let bodies = [
            extra,
            twice,
            self.save("x", base64),
            unknown_kind,
            no_entries,
        ];
        let each = bodies.into_iter();
        each.map(|body| refusal(CREATE, body, BAD_REQUEST))
            .collect()
    }

    fn names_secrets_and_staleness(&self) -> Vec<Refusal> {
        let older = "0".repeat(40);
        let invalid = (400, "invalid-name");
        let denied = (403, "denied-path");
        let stale = (409, "library-changed");
        vec![
            refusal(CREATE, self.save("../x", rules("a")), invalid),
            refusal(SAVE, self.save("rust/.git", rules("a")), invalid),
            refusal(
                CREATE,
                self.entry("x", written(".env", "K=1", "env")),
                denied,
            ),
            refusal(SAVE, self.entry("rust", written("k", "K", "a.pem")), denied),
            refusal(CREATE, save("x", &older, rules("a")), stale),
            refusal(SAVE, save("rust", &older, rules("a")), stale),
        ]
    }

    fn taken_and_unknown_names(&self) -> Vec<Refusal> {
        let not_kept = (409, "not-kept");
        vec![
            refusal(
                CREATE,
                self.save("rust", rules("a")),
                (409, "template-exists"),
            ),
            refusal(
                SAVE,
                self.save("nothing", rules("a")),
                (404, "template-not-found"),
            ),
            refusal(
                CREATE,
                self.entry("x", kept("rust/old.md", "old.md")),
                not_kept,
            ),
            refusal(
                SAVE,
                self.entry("rust", kept("secrets/.env", "x")),
                not_kept,
            ),
        ]
    }

    fn unsafe_entries(&self) -> Vec<Refusal> {
        let mut unknown_type = written("a", "a", "a");
        unknown_type["mergeType"] = json!("nonsense");
        let entries = [
            written("a", "a", "../out"),
            written("a", "a", ".git/hooks/x"),
            unknown_type,
            json!({"kind": "link", "template": "gone"}),
        ];
        let each = entries.into_iter().map(|entry| self.entry("x", entry));
        each.map(|body| refusal(CREATE, body, LIBRARY_ERROR))
            .collect()
    }

    fn fragment_clashes(&self) -> Vec<Refusal> {
        let twice = json!([written("a", "1", "a"), written("a", "2", "b")]);
        let inside = json!([written("a", "1", "a"), written("a/b", "2", "b")]);
        vec![
            refusal(
                CREATE,
                self.save("rust/CLAUDE.md", rules("a")),
                (409, "fragment-exists"),
            ),
            refusal(CREATE, self.save("x", twice), (409, "conflicting-fragment")),
            refusal(
                CREATE,
                self.save("x", inside),
                (409, "overlapping-fragments"),
            ),
        ]
    }

    fn save(&self, name: &str, entries: Value) -> Value {
        save(name, self.head, entries)
    }

    fn entry(&self, name: &str, entry: Value) -> Value {
        self.save(name, json!([entry]))
    }
}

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

#[test]
fn every_refused_save_answers_the_contract_and_writes_nothing() {
    let (sandbox, server) = authoring();
    let head = sandbox.library.head();
    for refused in refusals(&head) {
        let (id, path) = refused.operation;
        let body = &refused.body;
        let reply = server.post(path, &body.to_string());
        assert_eq!(reply.status, refused.status, "{body}: {}", reply.text());
        let answer = contract().check(id, &reply);
        assert_eq!(answer["error"], refused.word, "{body}");
        assert!(!answer["message"].as_str().unwrap().is_empty());
    }
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.status_lines(), Vec::<String>::new());
}
