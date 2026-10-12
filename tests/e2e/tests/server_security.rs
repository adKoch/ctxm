//! `ctxm serve` refuses requests from elsewhere as the contract says (`docs/api/README.md`,
//! Security): one hostile construct per test, and nothing in a project or the library changes.

use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::served_machine::{ServedMachine, CONFLICTED};
use ctxm_e2e::server_sandbox::{encoded, Reply, Served};

fn empty_server() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", "");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn assert_refused(reply: &Reply, status: u16, word: &str) {
    assert_eq!(reply.status, status, "{}", reply.text());
    assert!(
        reply.text().contains(&format!("\"error\":\"{word}\"")),
        "{}",
        reply.text()
    );
    let cors = reply
        .headers
        .iter()
        .find(|(name, _)| name.starts_with("access-control-"));
    assert_eq!(cors, None, "no CORS header is ever sent");
}

#[test]
fn a_request_without_the_token_is_unauthorized() {
    let (_sandbox, server) = empty_server();
    let request = server
        .request("GET", "/api/v1/templates")
        .without("Authorization");
    assert_refused(&server.send(request), 401, "unauthorized");
}

#[test]
fn a_request_with_another_token_is_unauthorized() {
    let (_sandbox, server) = empty_server();
    let wrong = format!("Bearer {}", "0".repeat(64));
    let request = server
        .request("GET", "/api/v1/templates")
        .header("Authorization", &wrong);
    assert_refused(&server.send(request), 401, "unauthorized");
}

#[test]
fn a_foreign_host_is_forbidden_for_the_api_and_the_page() {
    let (_sandbox, server) = empty_server();
    let host = format!("rebound.example:{}", server.port);
    for target in ["/api/v1/templates", "/"] {
        let request = server.request("GET", target).header("Host", &host);
        assert_refused(&server.send(request), 403, "forbidden");
    }
}

#[test]
fn a_foreign_origin_is_forbidden() {
    let (_sandbox, server) = empty_server();
    let request = server
        .request("GET", "/api/v1/templates")
        .header("Origin", "https://attacker.example");
    assert_refused(&server.send(request), 403, "forbidden");
}

#[test]
fn the_own_origin_is_accepted() {
    let (_sandbox, server) = empty_server();
    let own = format!("http://localhost:{}", server.port);
    let request = server
        .request("GET", "/api/v1/templates")
        .header("Origin", &own);
    assert_eq!(server.send(request).status, 200);
}

#[test]
fn an_unknown_operation_or_method_is_a_bad_request() {
    let (_sandbox, server) = empty_server();
    assert_refused(&server.get("/nothing"), 400, "bad-request");
    assert_refused(&server.get("/templates/compose"), 400, "bad-request");
}

#[test]
fn a_cors_preflight_is_forbidden() {
    let (_sandbox, server) = empty_server();
    let request = server
        .request("OPTIONS", "/api/v1/templates/compose")
        .without("Authorization")
        .header("Origin", "https://attacker.example")
        .header("Access-Control-Request-Method", "POST")
        .header(
            "Access-Control-Request-Headers",
            "authorization, content-type",
        );
    assert_refused(&server.send(request), 403, "forbidden");
}

#[test]
fn a_form_body_is_an_unsupported_media_type_and_composes_nothing() {
    let (sandbox, server) = empty_server();
    let before = snapshot_of(sandbox.library.path());
    let request = server.request("POST", "/api/v1/templates/compose").body(
        "application/x-www-form-urlencoded",
        b"name=x&join=link&sources=rust",
    );
    assert_refused(&server.send(request), 415, "unsupported-media-type");
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}

#[test]
fn a_body_over_16_mib_is_too_large() {
    let (_sandbox, server) = empty_server();
    let declared = (16 * 1024 * 1024 + 1).to_string();
    let request = server
        .request("POST", "/api/v1/templates/compose")
        .json("{}")
        .header("Content-Length", &declared);
    assert_refused(&server.send(request), 413, "too-large");
}

#[test]
fn an_unregistered_project_is_refused_before_it_is_read() {
    let served = ServedMachine::start();
    let elsewhere = served.machine.sandbox.home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("a folder");
    let query = format!("?project={}", encoded(&elsewhere.to_string_lossy()));
    for operation in ["/projects/status", "/projects/diff", "/projects/incoming"] {
        let reply = served.server.get(&format!("{operation}{query}"));
        assert_refused(&reply, 404, "not-registered");
    }
}

#[test]
fn a_registered_path_written_another_way_is_not_registered() {
    let served = ServedMachine::start();
    let path = format!("{}/", served.project(CONFLICTED).to_string_lossy());
    let reply = served
        .server
        .get(&format!("/projects/status?project={}", encoded(&path)));
    assert_refused(&reply, 404, "not-registered");
}

#[test]
fn a_denylisted_path_is_refused_for_the_merge_view_and_a_resolution_with_content() {
    let served = ServedMachine::start();
    let project = served.project(CONFLICTED);
    let before = snapshot_of(&project);
    let query = format!("{}&file=.env", served.project_query(CONFLICTED));
    assert_refused(
        &served.server.get(&format!("/projects/conflict{query}")),
        403,
        "denied-path",
    );
    let body = format!(
        r#"{{"project":{:?},"file":".env","content":{{"encoding":"utf-8","text":"KEY=1\n"}}}}"#,
        project.to_string_lossy()
    );
    let planned = served.server.post("/projects/resolution/plan", &body);
    assert_refused(&planned, 403, "denied-path");
    assert_eq!(snapshot_of(&project), before);
}
