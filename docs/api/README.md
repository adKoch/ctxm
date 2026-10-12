# The local server's API (release 0.1)

`openapi.yaml` beside this page is the contract between the local server (`ctxm serve`, TSK-018) and the web UI
(TSK-019, TSK-020): every operation with its request, response and error schemas and examples. This page holds what
the schemas cannot: which need each operation serves, the core function and the CLI command it matches, how text is
escaped, how the server keeps other web pages out, and what stays CLI-only. `scripts/check-api.sh` validates the
document as OpenAPI 3.x (it runs in `scripts/check.sh`).

Sources: REQ-001 §4.8 and §6, ADR-002, ADR-008, ADR-014. The CLI's behaviour (`../cli.md`) is the reference: an
operation answers what the matching command prints, in the same words.

## Operations
All paths are under `/api/v1`. Names and paths go in query parameters (a template name or file path may hold `/`),
raw and percent-encoded.

| Need (REQ-001 §4.8, §6) | Operation | Method and path | Core (`ctxm_core`) | CLI |
|---|---|---|---|---|
| browse | `getLibrary` | `GET /library` | the CLI's library resolution, `GitLibrary::commit` | the `library` record |
| browse | `listTemplates` | `GET /templates` | `LibraryStore::list_templates`, `Manifest::parse` | `templates` |
| browse | `getTemplate` | `GET /templates/detail?name=` | `LibraryStore::read_template`, `Manifest::parse` | (the `template.toml`) |
| browse | `getFragment` | `GET /fragments?path=` | `LibraryStore::{fragment_exists, read_fragment, is_executable, list_fragment_files}` | none |
| preview | `previewTemplate` | `GET /templates/preview?name=` | `library::flatten` (`Flattened`) | `show` |
| compose | `composeTemplate` | `POST /templates/compose` | copy: `compose_copy` then `LibraryWriter::store_copy`; link: see below | none |
| status | `listProjects` | `GET /projects` | `registry::parse_registry`, `Registry::projects` | (the registry) |
| status | `getProjectStatus` | `GET /projects/status?project=` | `status::project_status` | `status` |
| diff | `getLocalDiff` | `GET /projects/diff?project=[&file=]` | `status::compare`, `status::local_diff` | `diff` |
| diff | `getIncoming` | `GET /projects/incoming?project=[&file=]` | `update::plan_update` (no values) | `update --dry-run`, `diff --incoming` |
| merge | `getConflict` | `GET /projects/conflict?project=&file=` | `status::compare`, `resolve::find_marker`, the apply's code marks | (the file and `.ctxm/`) |
| resolve | `planResolution` | `POST /projects/resolution/plan` | `resolve::plan_resolve` with the content in place (below) | `resolve` (its checks) |
| resolve | `resolveConflict` | `POST /projects/resolution` | the same plan, then `ProjectFiles::write_all` | `resolve` |

- **Library.** Found as the CLI finds it (`CTXM_LIBRARY`, then `ctxm config library`, then the default) when the
  server starts; every request reads it at its current `HEAD` commit, which responses name.
- **Compose by link** has no core function yet: TSK-018 adds `compose_link`, the counterpart of `compose_copy`. It
  makes a `template.toml` with one `link` entry per source, in order, refuses what `compose_copy` refuses (a taken or
  non-canonical name, no source, a source twice, a missing or broken source, a cycle) by flattening the new template
  before anything is stored, and stores it as one library commit through the `LibraryWriter` port.
- **Projects** are only the registered ones (`../cli.md`, the registry). `project` is the absolute path as the
  registry lists it; any other path is `not-registered`, so the server never reads or writes a folder the user did
  not apply a template to. A registered folder that is gone is listed `missing`, never an error (ADR-004).
- **Incoming** makes the plan `ctxm -C <project> update --dry-run` makes (no `--var`, the same project built-ins),
  so `planId` is the identifier the CLI prints and `ctxm update --yes <planId>` applies exactly what the UI showed.
- **Resolve** with `content` writes that content to the conflicted file and clears its flag in one all-or-nothing
  `write_all`: the refusals are `plan_resolve`'s, checked against the content as if it were on disk (no marker may
  be left). Without `content` it is `ctxm resolve`: the file on disk is checked and only the lock changes. Either way
  `ctxm status` then shows the file `modified` or `unchanged`, not `conflicted` (REQ-001 §6). The plan identifier is
  hex SHA-256 over a version tag, the lock, the file on disk and the content: the same inputs give the same id.

## Text: raw or escaped (ADR-014 §4)
Every string that comes from a template, a library, a project or the registry is one of three kinds; the schema of
each field says which.
- **Labels** (`Label`: names, paths, sources, descriptions, variable names and values) carry both forms: `raw`, the
  exact string, used only to send back in a request, and `shown`, the core's `escaped` form (the CLI's escaping),
  the only one the UI displays as text.
- **Content** (`Content`: file and fragment bytes) is raw, `utf-8` text or `base64` for bytes that are not UTF-8,
  for the editor. The UI shows control and invisible characters visibly (as the CLI's diff writes them `\u{X}`) and
  never renders content as HTML.
- **Diff lines** (`DiffLine`) are exactly what `ctxm diff` prints: content escaped line by line with
  `escaped_keeping_lines`, paths with `escaped`. Error `message`s are the core's messages, already escaped.

Fixed words (file states, change kinds, merge types, marks, warnings, kept reasons, exit meanings) are plain strings
from closed lists, the same words as the CLI's porcelain records (`../cli.md`); they are never escaped. Kept reasons
(`conflict`, `deleted`, `created-and-edited`) belong to `unapply`, which the 0.1 API does not offer (below); an
unapply review added later reuses them as its `kept` words.

## Exit-code meanings
A project response carries `cli`: the exit code the matching command would give and its meaning, `success` (0),
`error` (1), `conflicts-left` (2) or `aborted` (3) (ADR-014 §5). `getProjectStatus` and `resolveConflict` give 2
while a file is conflicted, as `status` and `resolve` do; `getLocalDiff` gives 1 when a managed file cannot be read,
as `diff` does; every error response gives 1. `aborted` is never sent: the UI asks no question the server waits on.

## Security (ADR-008)
The server runs on the user's machine and can write the library and project files, so a page on another site must
not be able to drive it.
- **Localhost only.** The server binds `127.0.0.1` and nothing else; if it cannot listen there it does not start,
  and 0.1 has no option to bind another address.
- **A token per start.** Each start makes a new random 256-bit token and prints the UI's address with it in the URL
  fragment (`http://127.0.0.1:<port>/#token=<hex>`), which browsers never send to a server. The UI keeps it in
  `sessionStorage` and sends `Authorization: Bearer <token>` with every API request. A request without it, or with
  another, is `401 unauthorized` (compared in constant time). No cookie is used, so a browser never adds credentials
  on its own.
- **Host and Origin.** Every request, the UI's files included, must have `Host` `127.0.0.1:<port>` or
  `localhost:<port>`; any other is `403 forbidden` (a DNS-rebinding page has its own host name). A request with an
  `Origin` header other than `http://127.0.0.1:<port>` or `http://localhost:<port>` is `403 forbidden`.
- **No cross-origin access.** The server sends no `Access-Control-Allow-*` header and answers `OPTIONS` with 403, so
  another origin can neither send the token header nor read a response. A request with a body must be
  `application/json` (`415` otherwise), which no plain HTML form can send. Bodies over 16 MiB are `413`.
- **Headers.** API responses: `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`. The UI's page:
  `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'`, so it cannot be framed or load scripts from
  elsewhere.
- **What it writes.** Two operations write, nothing else: `composeTemplate` (a new template in the library: one
  commit, no project file) and `resolveConflict` (one managed file the lock marks conflicted, and the lock).
  Nothing is written to a project without the review the CLI shows: `resolveConflict` writes only the plan
  `planResolution` returned and the UI showed (the diff, the change, the `EXECUTABLE` flag and every code-running
  mark, the same as the `d` diff and marks of `ctxm apply`), named by its `planId`; a file edited since is
  `409 plan-changed`, nothing written. Apply, update and unapply stay with the CLI and its question (below).
- **Only managed files.** File content goes to or comes from the server only for a path the project's lock lists.
  Paths on the denylist (`.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, `id_rsa`, `id_dsa`, `id_ecdsa`,
  `id_ed25519`; any folder, case ignored) are never sent or accepted as content (`403 denied-path`; the CLI handles
  them). Nothing leaves the machine: secret detection belongs with uploads to a hosted server (later, ADR-008).

## What the 0.1 web UI does not do
`apply`, `update`, `unapply` and `update --all` stay CLI-only in 0.1; the UI offers none of them as a write.
- REQ-001 §4.8 gives the web UI browse, compose, preview, status and diff, merge and resolve; none of the four.
- Each writes many files that can run code after the review and question of ADR-008 and ADR-014 §3 (`--dry-run`,
  `--yes <id>`, the re-plan after `y`); the CLI is where that flow is built and tested. A server that cannot apply,
  update or unapply cannot be made to, whatever page reaches it.
- `update` is shown, read-only: `getIncoming` returns its review and diff with the plan identifier, and the UI names
  the command (`ctxm update --yes <planId>`) that applies exactly that plan.
- `unapply` decides per file what to keep and holds originals in `.ctxm/` (kept reasons `conflict`, `deleted`,
  `created-and-edited`); `update --all` walks the registry interactively, warns about uncommitted git changes and
  stops at the first conflict. Both are long, multi-project or multi-step reviews the CLI already gives.

## Errors
An error is `{ "error": <word>, "message": <escaped text>, "cli": {"code": 1, "meaning": "error"} }`.

| Status | Words |
|---|---|
| 400 | `bad-request`, `invalid-name`, `no-sources`, `duplicate-source` |
| 401 | `unauthorized` |
| 403 | `forbidden`, `denied-path` |
| 404 | `template-not-found`, `fragment-not-found`, `not-registered`, `not-listed` |
| 409 | `missing`, `not-managed`, `not-applied`, `not-conflicted`, `markers-left`, `unreadable`, `template-exists`, `fragment-exists`, `conflicting-fragment`, `occupied`, `detached-head`, `plan-changed` |
| 413, 415 | `too-large`, `unsupported-media-type` |
| 422 | `library-error`, `nothing-to-copy`, `plan-refused` |
| 500 | `history-broken`, `registry-unreadable`, `library-unreadable`, `write-failed` |
