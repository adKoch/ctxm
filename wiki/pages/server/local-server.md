---
covers: [crates/server/**, crates/cli/src/commands/serve.rs, tests/e2e/src/server_sandbox.rs, tests/e2e/src/server_sandbox/**, tests/e2e/src/served_machine.rs, tests/e2e/tests/server*.rs, tests/e2e/tests/cli_serve.rs]
reviewed: 2026-10-31
---
# The local server (`crates/server`)

Built in TSK-018: package `ctxm-server`, a library the CLI's `ctxm serve` (`crates/cli/src/commands/serve.rs`)
starts. axum 0.8 on a current-thread tokio runtime; every operation runs the synchronous core on the blocking pool
(`api::blocking`). User-facing description: `docs/cli.md` (`ctxm serve`), `docs/web-ui.md`.

## Layout
| Path | What it holds |
|---|---|
| `lib.rs` | `Settings` (library place, `RegistryReader`, port), `Server::bind`/`address`/`port`/`token`/`run`, `ServeError` |
| `guard.rs` | The router and the middleware every request passes (`local-security.md`) |
| `web_ui.rs`, `build.rs` | The UI embedded from `web/dist/` at compile time; the page with its nonce and CSP |
| `api/` | One file per operation group, `refusal.rs` (core error to contract word), `text.rs` (`Label`, `Content`), `request.rs` (extractors) |
| `state.rs`, `secret.rs`, `denylist.rs` | Shared state and the write lock, token and nonce, the denylist |

## How it reuses the CLI
- The CLI finds the library (`location::resolve`) and the registry file (`RegistryFile`) and hands them over: the
  server gets a path with its origin word and a `RegistryReader` the CLI implements with `RegistryFile::load`. The
  registry is read on each request, the library opened at `HEAD` on each request.
- What the CLI and the API must say alike lives once, in the core (TSK-047): fixed words (`crates/core/src/words.rs`),
  a change's diff (`status::ChangeSides`), `ProjectBuiltins::of_folder`, `UpdatePlan::is_up_to_date`.
- `getIncoming` plans with the registered path as `project.path`: the CLI registers the folder `current_dir` gives
  after `-C`, so the plan identifier is the one `ctxm -C <project> update --dry-run` prints.

## Conventions
- A handler checks the registry (`api::project::Project::registered`), then the denylist, before any project file
  is read. A request path must equal the registry's string exactly (`/a/b/` is not `/a/b`).
- Core errors become contract errors only in `api/refusal.rs`; messages are the core's `Display` (escaped). The
  server's own messages quote with `library::escaped`.
- Malformed queries and bodies are the contract's `bad-request` (axum's own rejections are mapped in
  `request.rs`); a JSON data error is 400 here, never axum's 422. Unknown API paths and methods are `bad-request`.
- The three writes (`composeTemplate`, `setTemplateDescription`, `resolveConflict`) hold `AppState::writing` from
  planning to writing.
- A malformed template name is `400 invalid-name` from one function, `api::template::check_name`
  (`check_storable`), before the template is read: `getTemplate`, `previewTemplate`, `setTemplateDescription`.
  Compose checks in the core. `getFragment` keeps `check_relative` (`a/.git` is `404` there).

## Testing
- `crates/server/tests/contract/` (one test binary): every operation over HTTP, each reply checked against
  `docs/api/openapi.yaml` by `oracle.rs` and `schema.rs` (status listed, body matches; objects are closed, so a field
  the contract lacks fails) and compared with the CLI's output for the same library and project. Here, not in
  `tests/e2e`, for this crate's JSON and YAML parsers (`serde_json`, `serde_norway`).
- `tests/e2e/tests/server_security.rs`, `server_ui.rs`: hostile requests (one construct each) and the page's
  headers, by status and error word.
- `server_compose_follow.rs`, `server_description.rs`, `server_library_write_guards.rs` (TSK-072): follow flags,
  clashes, description saves and their guards. Read a stored description with `Manifest::parse`: compose and
  `replace_description` quote it differently. Send the description save before a compose, which moves `HEAD`.
- Fixtures: `ctxm_e2e::server_sandbox::Served` starts `ctxm serve --port 0` and parses the printed address
  (`start_porcelain`: `testing/e2e.md`); its `Request` writes raw HTTP/1.1, so a test sets any `Host`, `Origin` or
  `Content-Length`.
  `served_machine::ServedMachine` is two registered projects, `game` conflicted and `site` with an update incoming.
- Page tests need `web/dist/` (`scripts/build.sh` before `cargo test`).

## Gotchas
- `build.rs` warns and embeds nothing without `web/dist/` (`cargo` alone, a clean checkout's `scripts/lint.sh`),
  so the build never needs Node; the page then answers 404 and `ctxm serve` says so.
- axum's `DefaultBodyLimit` stops a chunked body over 16 MiB when it is read.

See `api-contract.md`, `local-security.md`, `guard.md`, `../web-ui/screens/structure.md`.
