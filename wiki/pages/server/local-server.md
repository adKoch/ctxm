---
covers: [crates/server/src/**, crates/server/build.rs, crates/server/Cargo.toml, crates/cli/src/commands/serve.rs, tests/e2e/tests/cli_serve.rs]
reviewed: 2026-11-16
---
# The local server (`crates/server`)

Built in TSK-018: package `ctxm-server`, a library the CLI's `ctxm serve` (`crates/cli/src/commands/serve.rs`)
starts. axum 0.8 on a current-thread tokio runtime; every operation runs the synchronous core on the blocking pool
(`api::blocking`). User-facing description: `docs/cli.md` (`ctxm serve`), `docs/web-ui.md`.

## Layout
| Path | What it holds |
|---|---|
| `lib.rs` | `Settings` (library place, `RegistryReader`, port), `Server::bind`/`address`/`port`/`token`/`run`, `ServeError` |
| `guard.rs` | The router and the middleware every request passes (`local-security/README.md`) |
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
- The five writes (`composeTemplate`, `setTemplateDescription`, `createTemplate`, `saveTemplate`,
  `resolveConflict`) hold `AppState::writing` from planning to writing; `checkTemplate` writes nothing and takes
  no lock.
- A malformed template name is `400 invalid-name` from one function, `api::template::check_name`
  (`check_storable`), before the template is read: `getTemplate`, `previewTemplate`, `setTemplateDescription` and
  the template editor's four (`template-editor/README.md`).
  Compose checks in the core. `getFragment` keeps `check_relative` (`a/.git` is `404` there).
- `listTemplates` and `getTemplate` both answer `lineage` (TSK-131) from one function, `api::template::lineage_answer`
  over the core's `library::lineage` (`../core/library/lineage.md`): its `problem` is a field of the answer, never a
  refusal, so a cycle or a missing link never fails the list.

## Testing
Contract tests per operation, e2e guard and hostile-request tests, and their fixtures: `server-tests.md`.

## Gotchas
- `build.rs` warns and embeds nothing without `web/dist/` (`cargo` alone, a clean checkout's `scripts/lint.sh`),
  so the build never needs Node; the page then answers 404 and `ctxm serve` says so.
- axum's `DefaultBodyLimit` stops a chunked body over 16 MiB when it is read.

See `api-contract.md`, `local-security/README.md`, `local-security/guard.md`, `../web-ui/screens/structure/README.md`.
