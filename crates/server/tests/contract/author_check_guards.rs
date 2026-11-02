//! `checkTemplate` is guarded as every operation is (`docs/api/README.md`, Security; ADR-008):
//! without the token, for a foreign `Host` or `Origin`, or as a form, a check is refused before it
//! is planned; the same request from the UI is answered, so the refusal was the only thing in the
//! way. Here, not in `tests/e2e`, beside the check's other tests.

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::server_sandbox::Request;

use super::author_support::{authoring, rules, save};

const CHECK: &str = "/api/v1/templates/check?save=new";

#[test]
fn a_check_without_the_token_or_from_another_site_is_refused_and_the_page_is_answered() {
    let (sandbox, server) = authoring();
    let draft = save("base", &sandbox.library.head(), rules("# Rules\n")).to_string();
    let from_page = || server.request("POST", CHECK).json(&draft);
    let foreign_host = format!("rebound.example:{}", server.port);
    let hostile: [(Request, u16); 4] = [
        (from_page().without("Authorization"), 401),
        (from_page().header("Host", &foreign_host), 403),
        (
            from_page().header("Origin", "https://attacker.example"),
            403,
        ),
        (
            server
                .request("POST", CHECK)
                .body("application/x-www-form-urlencoded", draft.as_bytes()),
            415,
        ),
    ];
    let before = snapshot_of(sandbox.library.path());
    for (request, status) in hostile {
        assert_eq!(server.send(request).status, status);
    }
    assert_eq!(server.send(from_page()).status, 200);
    assert_eq!(snapshot_of(sandbox.library.path()), before);
}
