//! The version a request names is outside input (REQ-010 §2.7, network-security rules 1, 3, 13):
//! a malformed or unknown one gets the contract's refusal and leaks nothing, a read that takes no
//! version refuses one, and the guard stands before every read at a version. The writes:
//! `versions_writes.rs`.

use ctxm_e2e::server_sandbox::Request;

use super::oracle::contract;
use super::versions_support::versioned;

/// The reads that take a version, by operation and path.
const READS_AT_VERSION: [(&str, &str); 2] = [
    ("getTemplate", "/templates/detail"),
    ("previewTemplate", "/templates/preview"),
];

/// Versions the grammar refuses, as a query sends them: a path, encoded or not, a name's `@`, an
/// encoded slash, none, a leading zero, a lock file's ending, a revision, and one too long.
fn malformed() -> Vec<String> {
    let texts = [
        "..",
        "%2e%2e",
        "2.0@1",
        "2.0%2F..%2Fx",
        "",
        "2.01",
        "2.0-a.lock",
        "HEAD",
    ];
    let long = format!("2.0-{}", "a".repeat(61));
    texts
        .iter()
        .map(|text| text.to_string())
        .chain([long])
        .collect()
}

/// catches: a version outside the grammar reaches the store (a tag name, a path, a revision), or
/// is refused with another word or with what the library holds (a commit, its path).
#[test]
fn a_version_outside_the_grammar_is_an_invalid_version_on_every_read() {
    let versioned = versioned();
    for (operation, path) in READS_AT_VERSION {
        for version in malformed() {
            let target = format!("{path}?name=coding&version={version}");
            let refused = versioned.refused(operation, &target, 400);
            assert_eq!(refused["error"], "invalid-version", "{target}");
            assert!(
                !versioned.leaks_into(&refused.to_string()),
                "{target}: {refused}"
            );
        }
    }
}

/// catches: a version the template has no release of is read as the library is now, or as a
/// release of another template or another spelling, or is refused as a broken library
/// (`library-error`).
#[test]
fn a_version_the_template_has_no_release_of_is_not_found() {
    let versioned = versioned();
    let unknown = [
        "coding&version=9.9",
        "coding&version=1.0",
        "nothing&version=2.0",
        "coding&version=2.0.0",
    ];
    for (operation, path) in READS_AT_VERSION {
        for query in unknown {
            let target = format!("{path}?name={query}");
            let refused = versioned.refused(operation, &target, 404);
            assert_eq!(refused["error"], "version-not-found", "{target}");
            assert!(
                !versioned.leaks_into(&refused.to_string()),
                "{target}: {refused}"
            );
        }
    }
}

/// catches: a read that takes no version ignores one (the editor's read answering today's
/// template for an earlier version, which a save would then follow), or a read takes a
/// parameter twice or one the contract does not name.
#[test]
fn a_parameter_a_read_does_not_name_is_a_bad_request() {
    let versioned = versioned();
    let cases = [
        (
            "getTemplateForEditing",
            "/templates/edit?name=coding&version=2.0",
        ),
        (
            "listTemplateVersions",
            "/templates/versions?name=coding&version=2.0",
        ),
        ("getFragment", "/fragments?path=extra.md&version=2.0"),
        (
            "getTemplate",
            "/templates/detail?name=coding&version=2.0&version=3.0",
        ),
        ("getTemplate", "/templates/detail?name=coding&at=2.0"),
        (
            "previewTemplate",
            "/templates/preview?name=coding&commit=abcd",
        ),
    ];
    for (operation, target) in cases {
        let refused = versioned.refused(operation, target, 400);
        assert_eq!(refused["error"], "bad-request", "{target}");
    }
}

/// catches: the versions are listed or a version is read outside the request guard: without the
/// token, for another site's `Host` or `Origin`.
#[test]
fn a_version_read_without_the_token_or_from_another_site_is_refused() {
    let versioned = versioned();
    let server = &versioned.server;
    let reads = [
        (
            "listTemplateVersions",
            "/api/v1/templates/versions?name=coding",
        ),
        (
            "getTemplate",
            "/api/v1/templates/detail?name=coding&version=2.0",
        ),
    ];
    let foreign_host = format!("rebound.example:{}", server.port);
    for (operation, path) in reads {
        let from_page = || server.request("GET", path);
        let hostile: [(Request, u16); 3] = [
            (from_page().without("Authorization"), 401),
            (from_page().header("Host", &foreign_host), 403),
            (
                from_page().header("Origin", "https://attacker.example"),
                403,
            ),
        ];
        for (request, status) in hostile {
            let reply = server.send(request);
            assert_eq!(reply.status, status, "{path}: {}", reply.text());
            contract().check(operation, &reply);
        }
        assert_eq!(server.send(from_page()).status, 200, "{path}");
    }
}
