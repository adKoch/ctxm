---
covers: [crates/server/tests/**, web/tests/query-fields.test.ts, tests/e2e/src/server_sandbox.rs, tests/e2e/src/server_sandbox/**, tests/e2e/src/served_machine.rs, tests/e2e/tests/server*.rs]
reviewed: 2026-11-30
---
# Testing the local server

The server is tested over HTTP: its contract tests check every reply against `docs/api/openapi.yaml` and the CLI, and
the e2e tests send hostile requests and the writes' guards. Split from `local-server.md` (TSK-084).

## Contract tests
- `crates/server/tests/contract/` (one test binary): every operation over HTTP, each reply checked against
  `docs/api/openapi.yaml` by `oracle.rs` and `schema.rs` (status listed, body matches; objects are closed, so a field
  the contract lacks fails) and compared with the CLI's output for the same library and project. Here, not in
  `tests/e2e`, for this crate's JSON and YAML parsers (`serde_json`, `serde_norway`).
- The template editor (TSK-084): `author_reads.rs`, `author_writes.rs`, `author_refusals.rs` (one table of every
  refusal of create and save, then `HEAD` and `git status` unchanged), `author_library_state.rs` (a fragment shared
  with another template, uncommitted user work that stays); fixtures in `author_support.rs`. The server reads the
  library at `HEAD` on each request, so a test can commit more templates after `Served::start`.
- The draft check (TSK-093): `author_check.rs` compares a check's answer with the save's (all but `commit`) and
  sends `author_refusals::refusals` to the check, expecting the same words; `author_check_guards.rs` is its guard
  test (token, `Host`, `Origin`, a form), kept in this binary because the task's scope held no `tests/e2e` file. The
  contract binary can send raw requests too: `Served::request` with `.without(...)` or `.header(...)`.
- Several templates, the own layer and the draft's preview (TSK-162): `several_templates.rs`, `drafts.rs` on
  `draft_support.rs` (`draft-api.md`).
- Template versions: `versions.rs`, `versions_refusals.rs` and `versions_writes.rs` on `versions_support.rs`,
  `version_grammar.rs`, and `incoming_pins.rs`.
- The plan replies' clash warning: `plan_clashes*.rs` on `clash_support.rs`, and `words.rs`
  (`plan-warnings/testing.md`).
- Closed queries (`local-security/guard.md`): `query_fields.rs` sends every operation an undeclared field (hostile,
  very long), a declared one twice and each required one left out alone, and compares the whole
  `undeclaredParameter` example; `query_required.rs` each required one left out beside the optional ones, and each
  read its required fields alone, which is answered; read from the contract, nothing written (snapshots).
  `author_check.rs` compares `unreadableValue` for a bad `save`. The calls: `query_calls.rs`, only the
  operations tagged `library` or `projects`; a new one joins there (`Contract::operation_ids`). The stub's side:
  `web/tests/query-fields.test.ts`.
- Reviewing: the contract tests check replies only, so a request schema (`AuthorRequest` and its `discriminator`) is
  compared by hand with the serde structs (`api/author/request.rs`) and the stub's `author-request.ts`. A refusal
  table in a test is a long data file, not a long function: build it from small functions (30 lines).
  A check that reuses the save's step functions cannot drift in order or marks; refusals found only inside
  `library-git` (`unsaved-changes`) are not seen by a server-side check.

## E2e tests
- `tests/e2e/tests/server_security.rs`, `server_ui.rs`: hostile requests (one construct each) and the page's
  headers, by status and error word.
  `server_ui.rs` needs the web UI built: in a fresh worktree run `scripts/build.sh` before `scripts/test.sh`, or it
  fails (the web scripts link `web/node_modules`: `../development/git-work/worktrees.md`).
- `server_compose_follow.rs`, `server_description.rs`, `server_library_write_guards.rs` (TSK-072): follow flags,
  clashes, description saves and their guards. Read a stored description with `Manifest::parse`: compose and
  `replace_description` quote it differently. Send the description save before a compose, which moves `HEAD`.
- `server_author_guards.rs` (TSK-084): create and save without the token, for a foreign `Host` or `Origin`, as a
  form, by another method; each body is built when sent, as both writes need the current commit as `readAt`.

## Fixtures
- `ctxm_e2e::server_sandbox::Served` starts `ctxm serve --port 0` and parses the printed address (`start_porcelain`:
  `../testing/e2e/servers.md`); its `Request` writes raw HTTP/1.1, so a test sets any `Host`, `Origin` or
  `Content-Length`.
- `served_machine::ServedMachine` is two registered projects, `game` conflicted and `site` with an update incoming.
- Page tests need `web/dist/` (`scripts/build.sh` before `cargo test`).

See `local-server.md`, `local-security/guard.md`, `../testing/e2e/README.md`.
