---
covers: [docs/api/**, crates/server/**]
reviewed: 2026-10-12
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

## What the core does not have yet
Listed in `docs/api/README.md` too; TSK-046 adds them to the core, TSK-018 wires them up.
- **Every registered project:** `Registry::projects(template)` takes one template and the map is private;
  `listProjects` needs every template with its projects.
- **Compose by link:** `compose_link`, the counterpart of `compose_copy` (`../core/library/joining.md`), is TSK-046's
  to add: `link` entries in order, flattened before storing (cycles, missing sources), one library commit.
- **Resolve with content:** `plan_resolve` checks the file on disk. The server runs it with the submitted content in
  place of the file (an overlay of the `ProjectFiles` port) and writes the file and the lock in one `write_all`.
  Its plan identifier is new too. A missing file gets `create`, written with the lock's flag for it.
- **Code marks of a resolved file:** `apply::code::risks_of` is `pub(crate)`; the server needs it public or a core
  wrapper.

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
- A plain scalar holding `: ` (for example `description: Core: ...`) is a YAML error; quote it.
- vacuum reports a mismatched example as a warning only, hence `--fail-severity warn`.
