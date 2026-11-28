//! A read at a version is read-only (REQ-010 §2.7; network-security rules 2, 11, 13): a write the
//! page could send after reading an earlier version, following its commit or naming a version,
//! is refused and the library is left byte for byte as it was.

use ctxm_e2e::apply_sandbox::snapshot_of;
use serde_json::{json, Value};

use super::author_support::{rules, save};
use super::oracle::contract;
use super::versions_support::versioned;

/// A write and the refusal it must get.
struct Write {
    operation: &'static str,
    path: &'static str,
    body: Value,
    status: u16,
    word: &'static str,
}

/// catches: a write sent with the commit of a read at an earlier version, or naming a version,
/// changes the template as the library holds it now, so an edit of an old version replaces
/// today's template; or a refusal leaves something written.
#[test]
fn a_write_following_or_naming_an_earlier_version_is_refused_and_writes_nothing() {
    let versioned = versioned();
    let server = &versioned.server;
    let reply = server.get("/templates/detail?name=coding&version=2.0");
    let earlier = contract().check("getTemplate", &reply)["commit"].clone();
    let before = snapshot_of(versioned.sandbox.library.path());
    let head = versioned.sandbox.library.head();
    let writes = following(earlier.as_str().unwrap())
        .into_iter()
        .chain(naming(&head));
    for write in writes {
        let reply = server.post(write.path, &write.body.to_string());
        assert_eq!(
            reply.status,
            write.status,
            "{}: {}",
            write.path,
            reply.text()
        );
        let refused = contract().check(write.operation, &reply);
        assert_eq!(refused["error"], write.word, "{}", write.body);
    }
    assert_eq!(snapshot_of(versioned.sandbox.library.path()), before);
}

/// Each write read at `earlier`, the commit of release 2.0: stale, as the library moved on.
fn following(earlier: &str) -> Vec<Write> {
    let stale = |operation, path, body| Write {
        operation,
        path,
        body,
        status: 409,
        word: "library-changed",
    };
    vec![
        stale(
            "setTemplateDescription",
            "/templates/description",
            description(earlier),
        ),
        stale("saveTemplate", "/templates/edit", edit(earlier)),
        stale("checkTemplate", "/templates/check?save=edit", edit(earlier)),
    ]
}

/// Each write read at `head`, naming version 2.0: a field the request does not have.
fn naming(head: &str) -> Vec<Write> {
    let naming = |operation, path, mut body: Value| {
        body["version"] = json!("2.0");
        Write {
            operation,
            path,
            body,
            status: 400,
            word: "bad-request",
        }
    };
    vec![
        naming(
            "setTemplateDescription",
            "/templates/description",
            description(head),
        ),
        naming("saveTemplate", "/templates/edit", edit(head)),
    ]
}

fn description(read_at: &str) -> Value {
    json!({"name": "coding", "readAt": read_at, "description": "x"})
}

fn edit(read_at: &str) -> Value {
    save("coding", read_at, rules("# Old\n"))
}
