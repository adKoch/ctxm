//! The plan replies are guarded as every operation is, now that they carry the clash warning
//! (`docs/api/README.md`, Security; ADR-008; network-security rule 13): without the token, or
//! for a foreign `Host` or `Origin`, the request is refused before the project is read, names no
//! clash and writes nothing; the page's own request is answered, so the guard was the only
//! thing in the way. Here, beside the replies' other clash tests and their fixture.

use ctxm_e2e::expected_runs::snapshots;
use ctxm_e2e::server_sandbox::{Request, Served};

use super::clash_support::{side_by_side, CODING, PLAN_REPLIES};
use super::draft_support::project_query;
use super::oracle::contract;

/// catches: a plan reply, with its clash warning, answered to a request without the start
/// token or from another site.
#[test]
fn a_plan_reply_is_refused_without_the_token_or_from_another_site_and_names_no_clash() {
    let sandbox = side_by_side(&CODING);
    let server = Served::start(&sandbox);
    let foreign_host = format!("rebound.example:{}", server.port);
    let before = snapshots(&sandbox, sandbox.home());

    for (path, operation) in PLAN_REPLIES {
        let target = format!("/api/v1{path}{}", project_query(&sandbox));
        let from_page = || server.request("GET", &target);
        let hostile: [(Request, u16, &str); 3] = [
            (from_page().without("Authorization"), 401, "unauthorized"),
            (from_page().header("Host", &foreign_host), 403, "forbidden"),
            (
                from_page().header("Origin", "https://attacker.example"),
                403,
                "forbidden",
            ),
        ];
        for (request, status, word) in hostile {
            let reply = server.send(request);

            assert_eq!(reply.status, status, "{path}: {}", reply.text());
            assert_eq!(contract().check(operation, &reply)["error"], word);
            assert!(!reply.text().contains("coding"), "{path}: {}", reply.text());
        }
        let answered = server.send(from_page());
        assert_eq!(answered.status, 200, "{path}: {}", answered.text());
        assert!(answered.text().contains("\"state\":\"read\""), "{path}");
    }
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}
