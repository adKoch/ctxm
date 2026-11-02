//! The template editor's writes (`createTemplate`, `saveTemplate`) and its read are guarded as
//! every operation is: without the token, for a foreign `Host` or `Origin`, as a form, or by
//! another method a write is refused with the library left as it was; the same request from the
//! UI then writes, so the refusal was the only thing in the way (`docs/api/README.md`, Security;
//! REQ-002 §3, REQ-004 §4).

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::server_sandbox::{Request, Served};

const RUST: &str = "[template]\ndescription = \"Rust projects\"\n";
const CREATE: &str = "/api/v1/templates/new";
const SAVE: &str = "/api/v1/templates/edit";

struct Guarded {
    sandbox: ApplySandbox,
    server: Served,
}

impl Guarded {
    fn start() -> Self {
        let sandbox = ApplySandbox::empty();
        sandbox.template("rust", RUST);
        sandbox.commit();
        let server = Served::start(&sandbox);
        Self { sandbox, server }
    }

    /// The UI's request to `target`, read at the library's current commit.
    fn request(&self, target: &str) -> Request {
        self.server.request("POST", target).json(&self.body(target))
    }

    fn body(&self, target: &str) -> String {
        let head = self.sandbox.library.head();
        let name = if target == CREATE { "base" } else { "rust" };
        let entry = r##"{"kind":"written","path":"CLAUDE.md","content":{"encoding":"utf-8","text":"# Rules\n"},"executable":false,"target":"CLAUDE.md","render":false}"##;
        format!(r#"{{"name":"{name}","readAt":"{head}","variables":[],"entries":[{entry}]}}"#)
    }

    /// Each write, changed by `hostile`, gets `status` and leaves the library; then the UI's own
    /// request writes.
    fn assert_refused_then_written(&self, hostile: impl Fn(&Self, &str) -> Request, status: u16) {
        for target in [SAVE, CREATE] {
            let before = snapshot_of(self.sandbox.library.path());
            let reply = self.server.send(hostile(self, target));
            assert_eq!(reply.status, status, "{target}: {}", reply.text());
            assert_eq!(snapshot_of(self.sandbox.library.path()), before);
            let written = self.server.send(self.request(target));
            assert!(written.status < 300, "{target}: {}", written.text());
            assert_ne!(snapshot_of(self.sandbox.library.path()), before);
        }
    }
}

#[test]
fn a_template_save_without_the_token_writes_nothing() {
    let guarded = Guarded::start();
    let hostile =
        |guarded: &Guarded, target: &str| guarded.request(target).without("Authorization");
    guarded.assert_refused_then_written(hostile, 401);
}

#[test]
fn a_template_save_for_a_foreign_host_writes_nothing() {
    let guarded = Guarded::start();
    let host = format!("rebound.example:{}", guarded.server.port);
    let hostile = |guarded: &Guarded, target: &str| guarded.request(target).header("Host", &host);
    guarded.assert_refused_then_written(hostile, 403);
}

#[test]
fn a_template_save_from_a_foreign_origin_writes_nothing() {
    let guarded = Guarded::start();
    let hostile = |guarded: &Guarded, target: &str| {
        let request = guarded.request(target);
        request.header("Origin", "https://attacker.example")
    };
    guarded.assert_refused_then_written(hostile, 403);
}

#[test]
fn a_template_save_sent_as_a_form_writes_nothing() {
    let guarded = Guarded::start();
    let hostile = |guarded: &Guarded, target: &str| {
        let request = guarded.server.request("POST", target);
        request.body(
            "application/x-www-form-urlencoded",
            guarded.body(target).as_bytes(),
        )
    };
    guarded.assert_refused_then_written(hostile, 415);
}

#[test]
fn a_template_save_by_another_method_writes_nothing() {
    for method in ["PUT", "DELETE", "PATCH"] {
        let guarded = Guarded::start();
        let hostile = |guarded: &Guarded, target: &str| {
            let body = guarded.body(target);
            guarded.server.request(method, target).json(&body)
        };
        guarded.assert_refused_then_written(hostile, 400);
    }
}

#[test]
fn the_read_for_editing_needs_the_token_and_the_servers_own_host() {
    let guarded = Guarded::start();
    let target = "/api/v1/templates/edit?name=rust";
    let without = guarded
        .server
        .request("GET", target)
        .without("Authorization");
    assert_eq!(guarded.server.send(without).status, 401);
    let host = format!("rebound.example:{}", guarded.server.port);
    let foreign = guarded.server.request("GET", target).header("Host", &host);
    assert_eq!(guarded.server.send(foreign).status, 403);
    assert_eq!(
        guarded
            .server
            .send(guarded.server.request("GET", target))
            .status,
        200
    );
}
