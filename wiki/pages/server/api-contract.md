---
covers: [docs/api/**, crates/server/**]
reviewed: 2026-10-13
---
# The API contract

Written in TSK-017 (REQ-001 §4.8, §6; ADR-008, ADR-014) before the server (TSK-018) and the UI (TSK-019, TSK-020).
The contract is `docs/api/openapi.yaml`; the table of operations, needs, core functions and CLI commands is in
`docs/api/README.md`. This page says how to keep the contract and the code in step.

## Shape
- OpenAPI 3.1, base `/api/v1`. Names and paths travel in query parameters (`name`, `path`, `project`, `file`), raw:
  a template name or file path may hold `/`.
- Every operation names the core function it maps to and the CLI command whose output it mirrors. The server is an
  adapter like the CLI (`../architecture/ports-and-adapters.md`): it opens `GitLibrary` and `ProjectDir` and calls
  the same core functions, so the UI and the CLI cannot disagree.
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
Listed in `docs/api/README.md` too; the server (TSK-018, `local-server.md`) calls them.
- **Every registered project:** `Registry::every_project()` (`../core/history/registry.md`).
- **Compose by link:** `library::compose_link`, then `LibraryWriter::store_copy` (`../core/library/joining.md`).
  Since contract 0.2.0 (TSK-072, ADR-017) `composeTemplate` calls `library::compose`: `sources: [{ template,
  follow }]`, an optional `description`; a `join` is `bad-request`. Clashes: `409 variable-clash`, `entry-clash`.
- **Resolve with content:** `resolve::plan_resolve_with_content`; its `ResolvePlan` gives `id`, `change`,
  `executable`, `risks`, `before`/`content` for the diff, the write plan and `conflicts_left`
  (`../core/history/resolve.md`).
- **Code marks:** `apply::risks_of` is public; a resolution plan already carries them.

## Descriptions (TSK-072, REQ-003 §2.3)
- `setTemplateDescription` sends `getTemplate`'s `commit` back as `readAt` for `LibraryWriter::store_description`;
  its refusals: `../core/library/editing-descriptions.md`. A description that is no JSON string (`null`,
  `"\ud800"`) is `bad-request`.

## CLI-only in 0.1
`apply`, `update`, `unapply` and `update --all` are not offered by the UI: REQ-001 §4.8 does not list them, and their
review-question-replan flow (ADR-008, ADR-014 §3) lives in the CLI. `getIncoming` shows an update read-only with its
plan identifier, which `ctxm update --yes <id>` applies. Reasons in full: `docs/api/README.md`.

## Checking
`scripts/check-api.sh` (in `scripts/check.sh`) runs vacuum (`pkgs.vacuum-go`) with `docs/api/ruleset.yaml`: OpenAPI
3.x schema, examples against their schemas, unique `operationId`s, no unused component; any warning fails, no
remote reference is fetched. vacuum also accepts Swagger 2.0, so the script first requires `openapi: 3.x`.
- To see the check fail, give the script a broken copy (it takes a file path): rename `paths:`, point a `$ref` at a
  missing schema, or put a string in an integer example; each exits 1.
- Every core function the contract names must exist: grep `fn <name>` in `crates/` outside tests.
- The server's replies are checked against this document by its contract tests (`local-server.md`, Testing): a
  changed schema or a new error word fails them until the server follows, and a keyword or pattern the checker does
  not know fails them loudly (`crates/server/tests/contract/schema.rs` then needs it).
- A plain scalar holding `: ` (for example `description: Core: ...`) is a YAML error; quote it.
- vacuum reports a mismatched example as a warning only, hence `--fail-severity warn`.
