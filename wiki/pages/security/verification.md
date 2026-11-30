---
covers: [scripts/audit/tests/**, crates/server/tests/**, tests/e2e/tests/server_*.rs, tests/e2e/tests/cli*.rs]
reviewed: 2026-11-29
---
# How security is verified

What counts as a boundary change, the abuse cases and where their tests live; the rules are
`.claude/rules/network-security.md`.

## What crosses a boundary
A change counts when it touches a row of `trust-boundaries.md`: a new route, request field, response header,
denylisted name, write operation, path built from outside text, text printed or shown from a template, or an
environment variable read. Such a change comes with the test of its abuse case.

## Abuse cases and their tests
| Case | Where it is tested |
|---|---|
| Foreign Host or Origin, missing or wrong token, `OPTIONS`, wrong content type, oversize body | `tests/e2e/tests/server_security.rs` (one hostile construct each, in the guard's check order), `server_ui.rs` (headers, nonce, the socket on `127.0.0.1` only) |
| Writes without the token or from a foreign origin | `server_refused_writes.rs`, `server_library_write_guards.rs` |
| Denylisted path (`.env`, `*.key`, case variants): withheld, never sent or accepted | `crates/server/tests/contract/withheld.rs`, one test per route that sends content (`../server/local-security/writes.md`) |
| A stale plan: library or file changed since the review | `crates/server/tests/contract/resolution.rs` (`plan-changed`), `author_refusals.rs` and `description_writes.rs` (`library-changed`); the CLI side: `../core/history/update-and-unapply.md` |
| `..`, absolute and symlinked paths, case-colliding names | core and adapter unit tests (`../core/history/project-files/write-refusals.md`), probes in `../testing/probes/history/` |
| Hostile names and control sequences in output | `../testing/probes/cli-binary-probes/README.md`, `../cli/output-and-exit-codes/escaping.md` |
| The dependency audit and its refresh: hostile or missing data, a refresh that reached no upstream, configuration reaching its question | `scripts/audit/tests/` (`../testing/script-tests/README.md`), the cases in `audit/boundary.md` |
| A hostile pin in a lock (a branch, a tag, `HEAD~1`, a tag object's id, a release that moved or is gone); an undeclared, repeated or unreadable query field; a hostile `--yes` identifier | `tests/e2e/tests/cli_lock_pin_refusals.rs` and `cli_pin_object_ids.rs` (each reader refuses, nothing written), `crates/server/tests/contract/query_fields.rs`, `cli_yes_identifier_refusals.rs` (`../core/history/version-pins/README.md`, `../server/local-security/guard.md`) |
| The browser check: a late listener, a fixture reaching outside its root, a browser that outlives a KILL | `scripts/browser/tests/` (`../web-ui/checks/browser-drivers/boundary.md`, `kill-check.md`, `fixtures.md`) |
| A refusal that still wrote something | the refusal tests of the core and e2e suites check the files after it (`../testing/method/probing-refusals.md` for the rendering refusals) |

Abuse tests are ordinary tests in the folders above; nothing tags them as security tests
(`../testing/tests-and-tags.md`). The only test of a refusal is never deleted: the tester's scope review
(`../testing/tiers.md`) keeps it.

## What the release-tester tries
The cases above by hand against `ctxm serve` (`../testing/probes/server-probes.md`), and in the browser the page
checks in `../web-ui/checks/`.

## The owner decides
A new dependency with a non-permissive licence or a native build (`dependencies.md`), a bind address other than
`127.0.0.1`, and anything that sends local content off the machine (ADR-008, ADR-012).
