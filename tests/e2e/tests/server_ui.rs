//! `ctxm serve` serves the web UI from the binary with the contract's headers, listens on
//! 127.0.0.1 only and prints the tokened address (`docs/api/README.md`, Security). Needs the UI
//! built first (`scripts/build.sh`).

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::server_sandbox::{Reply, Served};

fn served() -> (ApplySandbox, Served) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rust", "");
    sandbox.commit();
    let server = Served::start(&sandbox);
    (sandbox, server)
}

fn page(server: &Served) -> Reply {
    let reply = server.send(server.request("GET", "/").without("Authorization"));
    assert_eq!(reply.status, 200, "{}", reply.text());
    reply
}

/// The nonce the page's CSP allows styles with.
fn policy_nonce(reply: &Reply) -> String {
    let policy = reply.header("content-security-policy").expect("a CSP");
    let start = policy.find("'nonce-").expect("a nonce") + "'nonce-".len();
    policy[start..]
        .split('\'')
        .next()
        .expect("closed")
        .to_string()
}

#[test]
fn the_page_has_the_contracts_policy_and_cannot_be_framed() {
    let (_sandbox, server) = served();
    let reply = page(&server);
    let nonce = policy_nonce(&reply);
    let expected =
        format!("default-src 'self'; style-src 'self' 'nonce-{nonce}'; frame-ancestors 'none'");
    assert_eq!(
        reply.header("content-security-policy"),
        Some(expected.as_str())
    );
    assert_eq!(reply.header("x-frame-options"), Some("DENY"));
    assert!(reply
        .header("content-type")
        .unwrap_or_default()
        .starts_with("text/html"));
}

#[test]
fn each_page_response_has_a_fresh_nonce_written_into_the_page() {
    let (_sandbox, server) = served();
    let (first, second) = (page(&server), page(&server));
    let nonce = policy_nonce(&first);
    assert_ne!(nonce, policy_nonce(&second));
    let meta = format!("<meta name=\"ctxm-csp-nonce\" content=\"{nonce}\">");
    assert!(first.text().contains(&meta), "{}", first.text());
    assert!(!first.text().contains("__CTXM_CSP_NONCE__"));
}

#[test]
fn the_pages_assets_come_from_the_server_itself() {
    let (_sandbox, server) = served();
    let html = page(&server).text();
    let assets: Vec<&str> = html
        .split('"')
        .filter(|part| part.starts_with("/assets/"))
        .collect();
    assert!(!assets.is_empty(), "the page links its assets: {html}");
    for asset in assets {
        let reply = server.send(server.request("GET", asset).without("Authorization"));
        assert_eq!(reply.status, 200, "{asset}");
        assert!(!reply.body.is_empty(), "{asset}");
        assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
    }
}

#[test]
fn api_responses_are_not_stored_or_sniffed() {
    let (_sandbox, server) = served();
    let reply = server.get("/library");
    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
}

#[test]
fn the_server_prints_a_tokened_address_on_127_0_0_1() {
    let (_sandbox, server) = served();
    assert_eq!(server.token.len(), 64);
    assert!(server.token.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert!(server.address().starts_with("http://127.0.0.1:"));
}

#[test]
fn the_server_listens_on_the_loopback_address_only() {
    let (_sandbox, server) = served();
    let ipv4 = local_addresses("/proc/net/tcp", server.port);
    assert!(!ipv4.is_empty(), "the socket is listed");
    assert!(
        ipv4.iter().all(|address| address.starts_with("0100007F")),
        "{ipv4:?}"
    );
    assert_eq!(
        local_addresses("/proc/net/tcp6", server.port),
        Vec::<String>::new()
    );
}

/// The local addresses (hex, as Linux lists them) of the sockets on `port`.
fn local_addresses(table: &str, port: u16) -> Vec<String> {
    let listed = std::fs::read_to_string(table).unwrap_or_default();
    let port = format!(":{port:04X}");
    let local = listed
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1));
    local
        .filter(|address| address.ends_with(&port))
        .map(str::to_string)
        .collect()
}
