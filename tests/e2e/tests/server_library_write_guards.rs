//! The two library writes (`composeTemplate`, `setTemplateDescription`) are refused, with the
//! library left as it was, without the token, for a foreign `Host` or `Origin`, as a form, and by
//! any other method; the same request from the UI then writes, so the refusal was the only thing
//! in the way (`docs/api/README.md`, Security; REQ-002 §3).

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::server_sandbox::{Request, Served};

const RUST: &str = "[template]\ndescription = \"Rust projects\"\n";

/// One write the UI would send: its operation and its body.
struct Write {
    target: &'static str,
    body: String,
}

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

    /// The description first: it is read at the current commit, which the compose then moves.
    fn writes(&self) -> [Write; 2] {
        let head = self.sandbox.library.head();
        [
            Write {
                target: "/api/v1/templates/description",
                body: format!(r#"{{"name":"rust","readAt":"{head}","description":"Rust crates"}}"#),
            },
            Write {
                target: "/api/v1/templates/compose",
                body: r#"{"name":"team","sources":[{"template":"rust","follow":true}]}"#.into(),
            },
        ]
    }

    fn request(&self, write: &Write) -> Request {
        self.server.request("POST", write.target).json(&write.body)
    }

    /// Each write, changed by `hostile`, gets `status` and leaves the library; then the UI's own
    /// request writes.
    fn assert_refused_then_written(&self, hostile: impl Fn(&Self, &Write) -> Request, status: u16) {
        for write in self.writes() {
            let before = snapshot_of(self.sandbox.library.path());
            let reply = self.server.send(hostile(self, &write));
            assert_eq!(reply.status, status, "{}: {}", write.target, reply.text());
            assert_eq!(snapshot_of(self.sandbox.library.path()), before);
            let written = self.server.send(self.request(&write));
            assert!(written.status < 300, "{}: {}", write.target, written.text());
            assert_ne!(snapshot_of(self.sandbox.library.path()), before);
        }
    }
}

#[test]
fn a_library_write_without_the_token_writes_nothing() {
    let guarded = Guarded::start();
    let hostile =
        |guarded: &Guarded, write: &Write| guarded.request(write).without("Authorization");
    guarded.assert_refused_then_written(hostile, 401);
}

#[test]
fn a_library_write_for_a_foreign_host_writes_nothing() {
    let guarded = Guarded::start();
    let host = format!("rebound.example:{}", guarded.server.port);
    let hostile = |guarded: &Guarded, write: &Write| guarded.request(write).header("Host", &host);
    guarded.assert_refused_then_written(hostile, 403);
}

#[test]
fn a_library_write_from_a_foreign_origin_writes_nothing() {
    let guarded = Guarded::start();
    let hostile = |guarded: &Guarded, write: &Write| {
        let request = guarded.request(write);
        request.header("Origin", "https://attacker.example")
    };
    guarded.assert_refused_then_written(hostile, 403);
}

#[test]
fn a_library_write_sent_as_a_form_writes_nothing() {
    let guarded = Guarded::start();
    let hostile = |guarded: &Guarded, write: &Write| {
        let request = guarded.server.request("POST", write.target);
        request.body("application/x-www-form-urlencoded", write.body.as_bytes())
    };
    guarded.assert_refused_then_written(hostile, 415);
}

#[test]
fn a_library_write_by_another_method_writes_nothing() {
    for method in ["GET", "PUT", "DELETE"] {
        let guarded = Guarded::start();
        let hostile = |guarded: &Guarded, write: &Write| {
            guarded
                .server
                .request(method, write.target)
                .json(&write.body)
        };
        guarded.assert_refused_then_written(hostile, 400);
    }
}
