---
covers: [docs/api/**, crates/server/**]
reviewed: 2026-11-01
---
# The API contract

Written in TSK-017 (REQ-001 §4.8, §6; ADR-008, ADR-014), before the server and the UI.
The contract is `docs/api/openapi.yaml`; the table of operations, needs, core functions and CLI commands is in
`docs/api/README.md`. This page says how to keep the contract and the code in step.

## Shape
- OpenAPI 3.1, base `/api/v1`. Names and paths travel in query parameters (`name`, `path`, `project`, `file`), raw:
  names and paths may hold `/`.
- Each operation names its core function and the CLI command it mirrors. The server is an
  adapter like the CLI (`../architecture/ports-and-adapters.md`): it opens `GitLibrary` and `ProjectDir` and calls
  the same core functions, so the UI and the CLI cannot disagree.
- A template name is checked with `check_storable` on every template operation except compose, which checks in the
  core (one server function, TSK-079: `local-server.md`): `../x` or `a/.git` is `400 invalid-name`, never 404.
- Classifying fields are the porcelain's fixed words (`../cli/porcelain.md`): file states, change kinds, merge
  types, marks, warnings. A new word in the core needs one in `openapi.yaml`'s enum too, as it needs one in
  `docs/cli.md`.
- `cli` on project responses gives the exit code the matching command would give, with the meanings `success`,
  `error`, `conflicts-left`, `aborted` (`../cli/output-and-exit-codes.md`).

## Text
Three kinds, each field's schema says which (ADR-014 §4):
- `Label { raw, shown }` for names, paths, sources, descriptions, variables: `shown` is `library::escaped`, the
  only form the UI displays; `raw` goes back in requests.
- `Content { encoding: utf-8 | base64, text }`: raw bytes for the editor.
- `DiffLine`: exactly the CLI's `local_diff` lines (escaped). Error `message`s are the core's `Display`, escaped.

## Core pieces built for the server (TSK-046)
Listed in `docs/api/README.md` too; the server (`local-server.md`) calls them.
- **Every registered project:** `Registry::every_project()` (`../core/history/registry.md`).
- **Compose:** since 0.2.0 (TSK-072, ADR-017) `library::compose`, then `LibraryWriter::store_copy`:
  `sources: [{ template, follow }]`, an optional `description`; a `join` is `bad-request`. Clashes:
  `409 variable-clash`, `entry-clash`.
- **Resolve with content:** `resolve::plan_resolve_with_content`; its `ResolvePlan` gives `id`, `change`,
  `executable`, `risks`, `before`/`content` for the diff, the write plan and `conflicts_left`
  (`../core/history/resolve.md`).
- **Code marks:** `apply::risks_of` is public; a resolution plan already carries them.

## Descriptions (TSK-072, REQ-003 §2.3)
- `setTemplateDescription` sends `getTemplate`'s `commit` back as `readAt` for `LibraryWriter::store_description`;
  a malformed name is `invalid-name` before its other refusals (TSK-077,
  `../core/library/editing-descriptions.md`). A description that is no JSON string (`null`, `"\ud800"`) is
  `bad-request`. A new write joins the three in `docs/api/README.md` and `AppState`'s doc.

## CLI-only in 0.1
`apply`, `update`, `unapply` and `update --all`: the UI offers none (REQ-001 §4.8; review flow:
ADR-008, ADR-014 §3). `getIncoming` shows an update read-only with the plan identifier
`ctxm update --yes <id>` applies (`docs/api/README.md`).

## Checking
`scripts/check-api.sh` (in `scripts/check.sh`) runs vacuum (`pkgs.vacuum-go`) with `docs/api/ruleset.yaml`: OpenAPI
3.x schema, examples against their schemas, unique `operationId`s, no unused component; any warning fails, no
remote reference is fetched. vacuum also accepts Swagger 2.0, so the script requires `openapi: 3.x`.
- To see it fail, give it a broken copy (a path): rename `paths:`, point a `$ref` nowhere, put a string in an
  integer example; it exits 1.
- Every core function named must exist: grep `fn <name>` in `crates/` outside tests.
- The server's replies are checked against this document by its contract tests (`local-server.md`, Testing): a
  changed schema or a new error word fails them until the server follows, and a keyword or pattern the checker does
  not know fails them loudly (`crates/server/tests/contract/schema.rs` then needs it).
- A plain scalar holding `: ` is a YAML error; quote it (`description: Core: ...`).
- A mismatched example is only a vacuum warning, hence `--fail-severity warn`.
